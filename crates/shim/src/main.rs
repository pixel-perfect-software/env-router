//! Installed as `~/.envrouter/shims/<tool>`, a symlink to this binary, with that directory
//! first on PATH. Each run routes one invocation: it finds the profile for the current
//! directory, sets that profile's variable for the tool, and execs the real tool found
//! further along PATH.
//!
//! Editors that start an agent from their own copy of it, like the Claude Code extension for
//! VS Code, run `~/.envrouter/bin/envrouter-shim <their binary> <args>` instead, through a
//! process-wrapper setting. The shim then routes that binary rather than searching PATH. An
//! extension that ships a script rather than a binary passes `<interpreter> <script> <args>`,
//! and the agent is the one whose extension folder holds the script.
//!
//! It must never stop someone from running their tool. A missing or broken config only
//! produces a warning, and the tool runs unrouted.

use std::collections::HashMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::{self, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{self, Command, ExitCode};

use envrouter_core::config::ConfigState;
use envrouter_core::mcp::{self, Launch};
use envrouter_core::platform::Platform;
use envrouter_core::programs::{self, is_executable, is_shim};
use envrouter_core::{config, paths, resolve, secrets, EXIT_TOOL_NOT_FOUND, MCP_VAR};

/// When set to `1`, print how this invocation would be routed, as one line of JSON, and exit
/// without running the tool. The app uses it to check a folder. Any other value is ignored, so
/// a stray `ENVROUTER_EXPLAIN=0` can't quietly stop every tool from running.
const EXPLAIN_VAR: &str = "ENVROUTER_EXPLAIN";
/// Set on what the shim runs: its process ID and its parent's. exec keeps both, so a shim that
/// finds its own here was exec'd by the program it ran, a wrapper further along PATH that looks
/// there for the tool and found the shim again, as VS Code's `copilot-shim` does. A tool run from
/// inside that program is a new process, with an ID of its own.
const RAN_VAR: &str = "ENVROUTER_SHIM_RAN";

fn main() -> ExitCode {
    let mut args = env::args_os();
    let argv0 = args.next().unwrap_or_default();
    let mut user_args: Vec<OsString> = args.collect();
    let home = env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let this_process = format!("{}:{}", process::id(), unix::process::parent_id());
    let Some(name) = Path::new(&argv0)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
    else {
        eprintln!("envrouter: can't tell which tool to run from {argv0:?}");
        return ExitCode::from(2);
    };
    // Not an absolute path, so never a program an editor hands the wrapper.
    if name == paths::SHIM_NAME
        && user_args
            .first()
            .is_some_and(|arg| arg == paths::SHIM_CONFIG_VERSION_ARG)
    {
        println!("{}", config::CONFIG_VERSION);
        return ExitCode::SUCCESS;
    }
    // Loaded before the tool is known: an editor's script names its agent only through it.
    let config = home
        .as_deref()
        .map_or(Ok(None), |home| config::load(&paths::root(home)));

    // `None` runs the program unrouted.
    let tool: Option<String>;
    let real;
    // Stays ahead of anything injected: the script an interpreter runs.
    let mut script = None;
    if name == paths::SHIM_NAME {
        let Some(found) = wrapped(&user_args, config.as_ref().ok().and_then(Option::as_ref)) else {
            eprintln!("envrouter: run this through a link named after a tool, such as ~/.envrouter/shims/claude, or as an editor's process wrapper, followed by the tool's full path");
            return ExitCode::from(2);
        };
        user_args.remove(0);
        if found.runs_script {
            script = Some(user_args.remove(0));
        }
        if found.tool.is_none() {
            eprintln!(
                "envrouter: can't tell which tool {} is. Running it without a profile.",
                found.program.display()
            );
        }
        tool = found.tool;
        real = found.program;
    } else {
        let Some(found) = find_real(&name, home.as_deref()) else {
            eprintln!(
                "envrouter: can't find `{name}` on PATH outside ~/.envrouter/shims. Is it installed?"
            );
            return ExitCode::from(EXIT_TOOL_NOT_FOUND);
        };
        if env::var_os(RAN_VAR).is_some_and(|ran| ran == this_process.as_str()) {
            return run_again_past_the_shims(&found, &name, &user_args);
        }
        tool = Some(name);
        real = found;
    }
    let route = tool
        .as_deref()
        .map_or_else(Route::none, |tool| route(&config, tool, home.as_deref()));
    let launch = route
        .launch
        .filter(|launch| launch.applies_to(&user_args))
        .filter(|_| env::var_os(MCP_VAR).is_none_or(|value| value != "0"));
    // Claude Code exits at startup when given servers on a machine whose admin manages them.
    let managed_by = launch
        .as_ref()
        .and_then(Launch::managed_by)
        .map(str::to_owned);
    let launch = launch.filter(|_| managed_by.is_none());
    // The user's own value of a variable injection would set, or that moves what it replaces.
    let set_by = launch
        .as_ref()
        .zip(home.as_deref())
        .and_then(|(launch, home)| launch.overridden_by(home, |name| env::var_os(name)))
        .map(str::to_owned);
    let launch = launch.filter(|_| set_by.is_none());

    if env::var_os(EXPLAIN_VAR).is_some_and(|value| value == "1") {
        let (var, value) = route.env.unzip();
        // The servers the run would get with every secret readable. Explaining never asks the
        // Keychain, so a check can't raise a prompt.
        let servers: Vec<&str> = launch
            .iter()
            .flat_map(|launch| &launch.servers)
            .map(|server| server.name.as_str())
            .collect();
        let explanation = serde_json::json!({
            "tool": tool,
            "profile": route.profile,
            "profileId": route.profile_id,
            "envVar": var,
            "value": value,
            "mcp": servers,
            "mcpManagedBy": managed_by,
            "mcpSetBy": set_by,
            // A path that isn't UTF-8 can't go in JSON as is, and failing here would abort.
            "real": real.to_string_lossy(),
        });
        println!("{explanation}");
        return ExitCode::SUCCESS;
    }

    if let (Some(path), Some(tool)) = (&managed_by, &tool) {
        eprintln!(
            "envrouter: {path} manages this machine's MCP servers, so {tool} runs without the profile's."
        );
    }
    if let (Some(var), Some(tool)) = (&set_by, &tool) {
        eprintln!("envrouter: {var} is set, so {tool} runs without the profile's MCP servers.");
    }
    let mut command = Command::new(&real);
    command.args(&script);
    if let (Some(home), Some(tool)) = (home.as_deref(), tool.as_deref()) {
        if let Some(var) = inherited_var(&config, home, tool) {
            command.env_remove(var);
        }
    }
    let launch = launch.filter(|launch| tool.as_deref().is_some_and(|tool| has_file(launch, tool)));
    if let (Some(launch), Some(home), Some(tool)) = (launch, home.as_deref(), tool.as_deref()) {
        let injection = inject(&launch, home, tool);
        // Ahead of the user's arguments, so none can land after a `--` they typed.
        command.args(&injection.args).envs(injection.env);
    }
    command.args(&user_args).env(RAN_VAR, this_process);
    if let Some((var, value)) = route.env {
        // Codex exits when its folder is missing. A save makes it, but it can be deleted since,
        // so it's made again here, inside home only, as a save does. A failure is the tool's to
        // report.
        let dir = Path::new(&value);
        if home.as_deref().is_some_and(|home| dir.starts_with(home)) && !dir.exists() {
            let _ = fs::create_dir_all(dir);
        }
        command.env(var, value);
    }
    let err = command.exec(); // Only returns on failure.
    eprintln!("envrouter: couldn't run {}: {err}", real.display());
    ExitCode::from(126)
}

/// Runs `real` once more, for the wrapper that brought the shim back. The first run routed it,
/// so its arguments and environment pass through as they are, and PATH loses every folder with a
/// shim for `tool`: the wrapper then finds the tool itself, or gives its own answer when there's
/// none, and the shim can't come round again. Anything run from inside it goes unrouted.
fn run_again_past_the_shims(real: &Path, tool: &str, args: &[OsString]) -> ExitCode {
    let mut command = Command::new(real);
    command.args(args);
    if let Some(path) = env::var_os("PATH") {
        let me = env::current_exe().and_then(fs::canonicalize).ok();
        command.env("PATH", programs::without_shims(&path, tool, me.as_deref()));
    }
    let err = command.exec(); // Only returns on failure.
    eprintln!("envrouter: couldn't run {}: {err}", real.display());
    ExitCode::from(126)
}

struct Route {
    /// The active profile's name.
    profile: Option<String>,
    /// Its id, which unlike the name is unique: the window compares owners by it.
    profile_id: Option<String>,
    /// The variable to set, if any.
    env: Option<(String, String)>,
    /// The MCP servers the profile hands this tool, if any.
    launch: Option<Launch>,
}

impl Route {
    fn none() -> Self {
        Self {
            profile: None,
            profile_id: None,
            env: None,
            launch: None,
        }
    }
}

fn route(
    config: &envrouter_core::Result<Option<ConfigState>>,
    tool: &str,
    home: Option<&Path>,
) -> Route {
    let Some(home) = home else {
        return Route::none();
    };
    let config = match config {
        Ok(Some(config)) => config,
        Ok(None) => return Route::none(),
        Err(err) => {
            warn(err, &format!("Running {tool} without a profile"));
            return Route::none();
        }
    };
    // A deleted working directory has no profile.
    let Ok(cwd) = env::current_dir() else {
        return Route::none();
    };
    let resolution = resolve::resolve(config, home, &cwd, tool);
    let launch = resolution.profile.and_then(|profile| {
        mcp::load_launch(home, &profile.id, tool)
            .inspect_err(|err| warn(err, &format!("Running {tool} without MCP servers")))
            .ok()
            .flatten()
    });
    Route {
        profile: resolution.profile.map(|p| p.name.clone()),
        profile_id: resolution.profile.map(|p| p.id.clone()),
        env: resolution.env,
        launch,
    }
}

/// The variable `tool` is handed its servers in, when the value it would inherit is one of
/// EnvRouter's: a nested run in a folder with no servers must not keep another profile's. Read
/// from the config, since such a folder has no manifest.
fn inherited_var<'a>(
    config: &'a envrouter_core::Result<Option<ConfigState>>,
    home: &Path,
    tool: &str,
) -> Option<&'a str> {
    let config = config.as_ref().ok()?.as_ref()?;
    let var = config
        .agents
        .get(tool)?
        .mcp
        .as_ref()?
        .config_var
        .as_deref()?;
    let value = env::var_os(var)?;
    Path::new(&value)
        .starts_with(paths::mcp(home))
        .then_some(var)
}

/// Whether the file the manifest's variable names is there, warning when it isn't: the agent
/// would be pointed at nothing.
fn has_file(launch: &Launch, tool: &str) -> bool {
    let Some(var) = launch.config_var.as_ref() else {
        return true;
    };
    if launch.servers.is_empty() || Path::new(&var.file).is_file() {
        return true;
    }
    eprintln!(
        "envrouter: {} is missing. Save in EnvRouter or run envrouter apply. Running {tool} without the profile's MCP servers.",
        var.file
    );
    false
}

/// What to add to the run, reading the Keychain only if the manifest lists a secret, which is a
/// remote server's header: a stdio server that needs one starts through the secrets helper, which
/// reads it itself. A server whose secret can't be read is left out, with a warning, rather than
/// started without it; one in a file named by a variable stays in, and fails to connect.
fn inject(launch: &Launch, home: &Path, tool: &str) -> mcp::Injection {
    if launch.secret_ids().is_empty() {
        return launch.inject(&HashMap::new());
    }
    let ids: Vec<&str> = launch.secret_ids().into_iter().collect();
    match secrets::read_through(
        &paths::keychain_helper(home),
        home,
        &ids,
        secrets::READ_TIMEOUT,
    ) {
        Ok(secrets) => {
            let injection = launch.inject(&secrets);
            let store = Platform::current().secret_store_name();
            for name in &injection.dropped {
                if launch.config_var.is_some() {
                    eprintln!("envrouter: the MCP server {name} needs a secret that isn't in the {store}. {tool} gets it without the secret, so it won't connect.");
                } else {
                    eprintln!("envrouter: the MCP server {name} needs a secret that isn't in the {store}. Running {tool} without it.");
                }
            }
            injection
        }
        Err(err) => {
            let injection = launch.inject(&HashMap::new());
            let names = injection.dropped.join(", ");
            if launch.config_var.is_some() {
                eprintln!("envrouter: couldn't read MCP secrets ({err}). {tool} gets {names} without them, so they won't connect.");
            } else {
                eprintln!(
                    "envrouter: couldn't read MCP secrets ({err}). Running {tool} without {names}."
                );
            }
            injection
        }
    }
}

/// One line on stderr: what went wrong, then what the shim does about it.
fn warn(err: &impl std::fmt::Display, then: &str) {
    // Some messages already end in a full stop.
    let err = err.to_string();
    eprintln!("envrouter: {}. {then}.", err.trim_end_matches('.'));
}
/// What an editor asks the shim to run.
struct Wrapped {
    /// The tool to route it as. `None`: it runs unrouted rather than not at all.
    tool: Option<String>,
    program: PathBuf,
    /// The argument after the program is a script inside the agent's extension.
    runs_script: bool,
}

/// What an editor asks the shim to run, named by its first argument: an absolute path to an
/// executable that isn't a shim. That's either the agent's binary, named after its command,
/// like the `.../native-binary/claude` the Claude Code extension passes, or an interpreter
/// followed by a script inside an installed copy of the agent's extension, like the
/// `<VS Code's own Node> .../resources/claude-code/cli.js` its builds without a native binary
/// pass. Anything else runs unrouted.
fn wrapped(args: &[OsString], config: Option<&ConfigState>) -> Option<Wrapped> {
    let program = Path::new(args.first()?);
    let me = env::current_exe().and_then(fs::canonicalize).ok();
    if !(program.is_absolute() && is_executable(program) && !is_shim(program, me.as_deref())) {
        return None;
    }
    let script_agent = config
        .zip(args.get(1))
        .and_then(|(config, script)| extension_agent(config, Path::new(script)));
    let runs_script = script_agent.is_some();
    let tool = script_agent.or_else(|| {
        program
            .file_name()
            .and_then(OsStr::to_str)
            .filter(|name| config::is_command_name(name))
            .map(str::to_owned)
    });
    Some(Wrapped {
        tool,
        program: program.to_path_buf(),
        runs_script,
    })
}

/// The agent whose editor extension holds `script`, a file somewhere inside an installed copy.
fn extension_agent(config: &ConfigState, script: &Path) -> Option<String> {
    if !(script.is_absolute() && script.is_file()) {
        return None;
    }
    let folders: Vec<&str> = script
        .ancestors()
        .skip(1)
        .filter_map(|dir| dir.file_name()?.to_str())
        .collect();
    config
        .agents
        .iter()
        .find(|(command, agent)| {
            config::is_command_name(command)
                && agent
                    .ide
                    .as_ref()
                    .is_some_and(|ide| folders.iter().any(|folder| ide.is_installed_copy(folder)))
        })
        .map(|(command, _)| command.clone())
}

/// The first `tool` on PATH that isn't a shim (`programs::find_real`, which the window's "is it
/// installed" shares).
fn find_real(tool: &str, home: Option<&Path>) -> Option<PathBuf> {
    programs::find_real(
        &env::var_os("PATH")?,
        tool,
        home.map(paths::shims).as_deref(),
        || env::current_exe().and_then(fs::canonicalize).ok(),
    )
}
