//! The persisted profile model and `~/.envrouter/config.json` I/O.
//!
//! These structs mirror the frontend's TypeScript types; serde renames fields to camelCase.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

pub const CONFIG_FILE: &str = "config.json";

/// Bump when the file's shape changes, and migrate older versions in [`load`].
///
/// 2 added the MCP server library (`mcpServers`), each profile's selection from it, and the
/// agents' MCP descriptors (`agents`). Every new field defaults to empty, so a version 1 file
/// reads as a version 2 one with no servers.
///
/// 3 added each agent's editor hook (`agents.*.ide`), so the CLI can route an editor extension
/// without the window. It defaults to none, so a version 2 file reads as is.
///
/// 4 added the subcommands that take no injected MCP options (`agents.*.mcp.skipSubcommands`).
/// It defaults to empty, so a version 3 file reads as is.
///
/// 5 added the files whose presence turns injection off (`agents.*.mcp.skipIfPresent`). It
/// defaults to empty, so a version 4 file reads as is; the window writes it on every save, and
/// the CLI adds the registry's (`agents::with_agents`).
///
/// 6 added the `codex` MCP dialect, and turned each agent's `mcpFiles.projectFile` (a name or
/// null) into `projectFiles` (a list, whose entries may sit in a subfolder). The old key still
/// reads, as a list of one or none, so a version 5 file reads as is. The bump is for older readers, whose [`McpDialect`] can't parse `codex` and fail the whole
/// file (a 0.9.0 shim warns "unknown variant `codex`" and runs every agent unrouted, since the
/// parse fails before the version is checked): a CLI save sees the installed shim's version and
/// installs one that reads it (`commands::cli_installs`).
///
/// 7 added the options an agent reads ahead of its subcommand (`agents.*.mcp.optionsBeforeSubcommand`),
/// so the shim finds a skipped subcommand past them (`codex -C ~/proj queue`). It defaults to
/// none, the first-argument rule every agent had, so a version 6 file reads as is; the window
/// writes it on every save, and the CLI adds the registry's (`agents::with_agents`). The bump keeps
/// an older CLI, which would drop the key it doesn't know, from saving the file without it; a CLI
/// save installs a shim that reads 7 (`commands::cli_installs`).
///
/// 8 added the `ws` transport (`mcpServers.*.transport: "ws"`), Claude Code's WebSocket servers,
/// which only the Claude dialect takes (`McpDialect::takes`). Nothing else changed, so a version 7
/// file reads as is. The bump is for older readers. Their `McpServer` can't parse `ws` and fails
/// the whole file before checking the version (a 0.11 shim warns and runs every agent unrouted), so
/// a CLI save installs a shim that reads 8 (`commands::cli_installs`). From this version on,
/// `parse` reports a newer file it can't parse as newer, not as malformed.
///
/// 9 added the `qwen` dialect, the variable an agent's servers can be handed over in
/// (`agents.*.mcp.configVar`, with `configArg` now optional) and the variables that turn injection
/// off (`agents.*.mcp.skipIfSet`). Every new field defaults, so a version 8 file reads as is. The
/// bump is for older readers: their `McpDialect` can't parse `qwen` (a 0.11 shim would warn and run
/// every agent unrouted), and a 0.11 CLI would drop the new keys on save. A CLI save installs a
/// shim that reads 9 (`commands::cli_installs`).
pub const CONFIG_VERSION: u32 = 9;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolConfig {
    pub env_var: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub trigger_paths: Vec<String>,
    /// Keyed by the command the shim stands in for, e.g. `claude`.
    #[serde(default)]
    pub tools: BTreeMap<String, ToolConfig>,
    /// The library servers this profile's folders get, keyed by server name. They go to every
    /// agent with an MCP descriptor, whether or not the profile sets that agent's folder.
    #[serde(default)]
    pub mcp_servers: BTreeMap<String, McpUse>,
}

/// How a profile uses one library server.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpUse {
    /// Tools the agent is told not to use. A deny list, so tools a server adds later are on.
    #[serde(default)]
    pub disabled_tools: Vec<String>,
}

/// One MCP server in the library, in no particular agent's format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "transport", rename_all = "camelCase")]
pub enum McpServer {
    #[serde(rename_all = "camelCase")]
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<McpValue>,
        #[serde(default)]
        env: BTreeMap<String, McpValue>,
    },
    /// Streamable HTTP.
    #[serde(rename_all = "camelCase")]
    Http {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, McpValue>,
    },
    /// Deprecated in the MCP spec (SEP-2596); kept while agents still take it.
    #[serde(rename_all = "camelCase")]
    Sse {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, McpValue>,
    },
    /// WebSocket, Claude Code's alone and outside the MCP spec: header-only sign-in, no OAuth.
    /// Only dialects whose `takes` says so get it. Added in version 8.
    #[serde(rename_all = "camelCase")]
    Ws {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, McpValue>,
    },
}

impl McpServer {
    /// Every value that can hold a secret: args, env values and headers.
    pub fn values(&self) -> Box<dyn Iterator<Item = &McpValue> + '_> {
        match self {
            McpServer::Stdio { args, env, .. } => Box::new(args.iter().chain(env.values())),
            McpServer::Http { headers, .. }
            | McpServer::Sse { headers, .. }
            | McpServer::Ws { headers, .. } => Box::new(headers.values()),
        }
    }

    /// The ids of the Keychain secrets this server needs.
    pub fn secret_ids(&self) -> BTreeSet<&str> {
        self.values().filter_map(McpValue::secret_id).collect()
    }
}

/// A plain string, or a reference to a secret kept in the Keychain. The secret's value never
/// appears in `config.json`, in a rendered file or on a command line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpValue {
    Plain(String),
    Secret { secret: String },
}

impl McpValue {
    /// The id of the secret this refers to, if it is one.
    pub fn secret_id(&self) -> Option<&str> {
        match self {
            McpValue::Secret { secret } => Some(secret),
            McpValue::Plain(_) => None,
        }
    }
}

/// What EnvRouter knows about an agent beyond its variable. The window writes these from its
/// registry (`src/lib/agents.json`) on every save, and the CLI fills them from the same file
/// ([`crate::agents`]), so Rust never needs an agent's name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDef {
    /// How to hand the agent MCP servers at launch. `None`: it gets none.
    #[serde(default)]
    pub mcp: Option<McpInjection>,
    /// Where the agent keeps MCP servers of its own, so the window can offer to import them.
    #[serde(default)]
    pub mcp_files: Option<McpFiles>,
    /// How the agent's editor extension can be told to run through the shim. Added in version
    /// 3; older configs have none until the window or the CLI saves.
    #[serde(default)]
    pub ide: Option<IdeHook>,
}

/// An editor extension that runs its own copy of the agent but takes a process-wrapper
/// setting: the editor then runs `<wrapper> <its binary> <args>`. It must keep ignoring unknown
/// fields: the registry's `ide` also holds the window's own `note`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeHook {
    /// The extension's process-wrapper setting, e.g. `claudeCode.claudeProcessWrapper`.
    pub setting: String,
    /// The extension's id, e.g. `anthropic.claude-code`. Installed copies are folders named
    /// `<id>-<version>[-<platform>]`.
    pub extension: String,
}

impl IdeHook {
    /// Whether a folder named `name` is an installed copy of the extension. The version after
    /// the id keeps `anthropic.claude-code` from matching an `anthropic.claude-code-nightly`.
    pub fn is_installed_copy(&self, name: &str) -> bool {
        name.strip_prefix(self.extension.as_str())
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()))
    }
}

/// Where an agent keeps its own MCP config, in its `mcp` dialect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpFiles {
    /// In the agent's config folder: the one a profile points it at, or `default_dir`.
    pub user_file: String,
    /// Where the agent looks without its variable, e.g. `~` for Claude's `~/.claude.json`.
    pub default_dir: String,
    /// In a project folder, each relative to it: `.mcp.json`, `.github/mcp.json`. This was one
    /// `projectFile`, a name or null, which still reads as a list of one or none.
    #[serde(default, alias = "projectFile", deserialize_with = "one_or_many")]
    pub project_files: Vec<String>,
}

/// A list of strings written as null, one string or an array, for fields that used to hold one.
fn one_or_many<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Shape {
        None,
        One(String),
        Many(Vec<String>),
    }
    Ok(match Shape::deserialize(deserializer)? {
        Shape::None => Vec::new(),
        Shape::One(file) => vec![file],
        Shape::Many(files) => files,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInjection {
    /// The config file format the agent reads.
    pub dialect: McpDialect,
    /// One argument is this followed by what the dialect renders for one server: a rendered
    /// file's path (Claude, Copilot) or `mcp_servers.<name>=<inline table>` (Codex), e.g.
    /// `--mcp-config=`. It must hold an `=`: Claude's flags take several values, so
    /// `--mcp-config <file>` as two arguments would swallow whatever the user typed next, a
    /// subcommand or a prompt.
    #[serde(default)]
    pub config_arg: Option<String>,
    /// The variable the shim sets to the profile's rendered file, for a dialect that takes its
    /// servers that way (`McpDialect::loads_through_variable`). Exactly one of this and
    /// `config_arg` is set. Added in version 9.
    #[serde(default)]
    pub config_var: Option<String>,
    /// Followed by the tools to turn off, in the dialect's form, e.g. `--disallowedTools=`.
    /// `None`: the agent can't turn tools off by flag.
    #[serde(default)]
    pub deny_arg: Option<String>,
    /// Any of these among the user's own arguments turns injection off for that run.
    #[serde(default)]
    pub skip_any_args: Vec<String>,
    /// A run whose subcommand is one of these gets no injection: some refuse any option ahead
    /// of them (`claude plugin test`). Where the subcommand sits is `options_before_subcommand`'s
    /// to say. Added in version 4.
    #[serde(default)]
    pub skip_subcommands: Vec<String>,
    /// `None` means the agent reads a subcommand only as its first argument (Claude reads
    /// `claude --debug daemon` as a prompt); `Some` means it reads one past the options ahead
    /// of it (`codex -C ~/proj queue`), and these name the options that take a value. Added in
    /// version 7.
    #[serde(default)]
    pub options_before_subcommand: Option<LeadingOptions>,
    /// While any of these files exists, the agent gets no injection: it refuses MCP servers
    /// given at launch (Claude Code exits at startup when an enterprise `managed-mcp.json` is
    /// present). Absolute paths. Added in version 5.
    #[serde(default)]
    pub skip_if_present: Vec<String>,
    /// While any of these variables is set to something non-empty, the agent gets no injection:
    /// setting `config_var` would replace what the user chose. A value inside
    /// `~/.envrouter/mcp` is EnvRouter's own and doesn't count. Added in version 9.
    #[serde(default)]
    pub skip_if_set: Vec<String>,
}

/// The options an agent reads ahead of its subcommand that take a value, so the shim can step
/// past them. An attached value (`--cd=dir`, `-Cdir`) is a word of its own and is never listed;
/// a dashed word listed nowhere takes no value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeadingOptions {
    /// Each takes the next word as its value.
    #[serde(default)]
    pub take_one: Vec<String>,
    /// Each takes every next word up to one starting with `-`.
    #[serde(default)]
    pub take_many: Vec<String>,
}

/// How an agent is handed MCP servers, named after the agent that defined it. Several agents can
/// share one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum McpDialect {
    /// `{"mcpServers": {...}}` as Claude Code's `--mcp-config` reads it.
    Claude,
    /// Copilot CLI's `--additional-mcp-config`: Claude's shape plus a required `tools` list.
    Copilot,
    /// Codex CLI's `--config=mcp_servers.<name>={…}`: one inline TOML table per server, as the
    /// argument itself, with no file.
    Codex,
    /// Qwen Code's settings file, `{"$version": 4, "mcpServers": {…}}`: one file holding every
    /// server, named by a variable rather than an argument.
    Qwen,
}

impl McpDialect {
    /// Whether this dialect can hand `server` to its agent: Codex has no SSE transport; only
    /// Claude Code takes WebSocket. The window's copy of this table is `src/lib/transports.json`.
    pub fn takes(self, server: &McpServer) -> bool {
        match server {
            McpServer::Stdio { .. } | McpServer::Http { .. } => true,
            McpServer::Sse { .. } => self != McpDialect::Codex,
            McpServer::Ws { .. } => self == McpDialect::Claude,
        }
    }

    /// Whether the servers reach the agent as one file named by a variable
    /// (`McpInjection::config_var`) rather than as arguments.
    pub fn loads_through_variable(self) -> bool {
        self == McpDialect::Qwen
    }

    /// Whether the agent merges a server it is handed with a same-name one from its own files,
    /// key by key, instead of letting one replace the other. Codex does, and refuses to start
    /// when the two end up with keys of different transports. Data only: reading the files is
    /// the backend's (`envrouter_ops::mcp_clash`), so `core` and the shim stay free of a parser.
    pub fn merges_same_name(self) -> bool {
        self == McpDialect::Codex
    }

    /// The server names the agent keeps for its own servers: Codex's `codex_apps` and
    /// `codex_tui`. A library server of that name would be merged into them.
    pub fn reserved_names(self) -> &'static [&'static str] {
        match self {
            McpDialect::Claude | McpDialect::Copilot | McpDialect::Qwen => &[],
            McpDialect::Codex => &["codex_apps", "codex_tui"],
        }
    }
}

impl Profile {
    /// The tool's settings, if this profile routes it. An empty path means "not configured",
    /// so a half-filled form can still be saved.
    pub fn tool(&self, name: &str) -> Option<&ToolConfig> {
        self.tools
            .get(name)
            .filter(|tool| !tool.path.trim().is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigState {
    /// A file without one predates versioning, so it's version 1, not the current version.
    #[serde(default = "first_version")]
    pub version: u32,
    pub profiles: Vec<Profile>,
    /// The server library, keyed by the name agents see.
    pub mcp_servers: BTreeMap<String, McpServer>,
    /// Keyed by command, like `Profile::tools`.
    pub agents: BTreeMap<String, AgentDef>,
}

fn first_version() -> u32 {
    1
}

impl Default for ConfigState {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            profiles: Vec::new(),
            mcp_servers: BTreeMap::new(),
            agents: BTreeMap::new(),
        }
    }
}

/// Reads `config.json` from `dir`, or `None` if there isn't one yet.
pub fn load(dir: &Path) -> Result<Option<ConfigState>> {
    let path = dir.join(CONFIG_FILE);
    match fs::read(&path) {
        Ok(bytes) => parse(&path, &bytes).map(Some),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(Error::Io { path, source }),
    }
}

/// What `bytes`, read from `path`, make of config.json: the config, or why not. [`load`] is
/// this over a read; a caller that has to act on the very bytes it classified (Start Over backs
/// them up) reads once and calls this.
pub fn parse(path: &Path, bytes: &[u8]) -> Result<ConfigState> {
    let text = std::str::from_utf8(bytes).map_err(|_| Error::Io {
        path: path.to_path_buf(),
        source: std::io::Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"),
    })?;
    let config: ConfigState = match serde_json::from_str(text) {
        Ok(config) => config,
        Err(source) => {
            // A file from a newer release may hold what this one can't parse (a new transport or
            // dialect): say it is newer, not malformed, so the window doesn't offer Start Over.
            #[derive(Deserialize)]
            struct Stamp {
                #[serde(default = "first_version")]
                version: u32,
            }
            if serde_json::from_str::<Stamp>(text).is_ok_and(|stamp| stamp.version > CONFIG_VERSION)
            {
                return Err(newer(path));
            }
            return Err(Error::Json {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    if config.version > CONFIG_VERSION {
        return Err(newer(path));
    }
    Ok(config)
}

fn newer(path: &Path) -> Error {
    Error::Invalid(format!(
        "{} is from a newer version of EnvRouter. Update EnvRouter to use it.",
        path.display()
    ))
}

/// The name of Start Over's `n`th backup of config.json: `config.json.bak`, then
/// `config.json.bak-2`, ...
pub fn backup_file_name(n: u32) -> String {
    if n <= 1 {
        format!("{CONFIG_FILE}.bak")
    } else {
        format!("{CONFIG_FILE}.bak-{n}")
    }
}

/// The ids of the secrets Start Over's backups in `dir` still name. A backup is a config.json
/// that wouldn't parse, so its ids are found by looking for `"secret": "<ID>"` in the text. A
/// secret stays in the store while a backup names it, so putting the backup back brings the
/// servers' secrets with it.
pub fn backed_up_secret_ids(dir: &Path) -> BTreeSet<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return BTreeSet::new();
    };
    let is_backup = |name: &str| {
        name == backup_file_name(1)
            || name
                .strip_prefix(&format!("{CONFIG_FILE}.bak-"))
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    entries
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_name().to_str().is_some_and(is_backup))
        .filter_map(|entry| fs::read(entry.path()).ok())
        .flat_map(|bytes| secret_ids_in(&String::from_utf8_lossy(&bytes)))
        .collect()
}

/// Every `"secret": "<ID>"` in `text`, which needn't be valid JSON.
fn secret_ids_in(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for (at, _) in text.match_indices("\"secret\"") {
        let rest = text[at + "\"secret\"".len()..].trim_start();
        let Some(rest) = rest.strip_prefix(':') else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('"') else {
            continue;
        };
        if let Some((id, _)) = rest.split_once('"') {
            if is_secret_id(id) {
                ids.push(id.to_string());
            }
        }
    }
    ids
}

/// Like [`load`], but creates the directory and an empty config if they're missing. A
/// malformed file is an error, never silently replaced.
pub fn load_or_init(dir: &Path) -> Result<ConfigState> {
    if let Some(config) = load(dir)? {
        return Ok(config);
    }
    let config = ConfigState::default();
    save(dir, &config)?;
    Ok(config)
}

pub fn save(dir: &Path, config: &ConfigState) -> Result<()> {
    let json =
        serde_json::to_string_pretty(&as_saved(config)).expect("ConfigState always serializes");
    let file = dir.join(CONFIG_FILE);
    let Some(target) = write_target(&file) else {
        return Err(Error::Invalid(format!(
            "{} links to a file that doesn't exist. Fix the link, then save again.",
            file.display()
        )));
    };
    write_atomic(&target, format!("{json}\n"))
}

/// Where a write to `file` lands: through symlinks, so a file kept in a dotfiles repository
/// and linked into place stays a link (the rename in [`write_atomic`] would replace the link
/// itself). `None` for a link whose target is missing, say dotfiles on a volume that isn't
/// mounted: writing would replace the link with a new file, so the caller refuses.
pub fn write_target(file: &Path) -> Option<PathBuf> {
    match fs::canonicalize(file) {
        Ok(target) => Some(target),
        Err(_) if fs::symlink_metadata(file).is_ok_and(|meta| meta.is_symlink()) => None,
        Err(_) => Some(file.to_path_buf()),
    }
}

/// `config` as [`save`] writes it: at the current version.
pub fn as_saved(config: &ConfigState) -> ConfigState {
    ConfigState {
        version: CONFIG_VERSION,
        ..config.clone()
    }
}

/// Holds `dir`'s save lock until the returned file is dropped, so the window and the CLI never
/// read, compare and write the config at the same time. Advisory: a hand edit doesn't take it.
pub fn lock(dir: &Path) -> Result<File> {
    lock_file(&dir.join("config.lock"))
}

/// Holds an exclusive lock on `path`, creating it, until the returned file is dropped.
pub fn lock_file(path: &Path) -> Result<File> {
    let path = path.to_path_buf();
    let io_err = |source| Error::Io {
        path: path.clone(),
        source,
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io_err)?;
    }
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(io_err)?;
    file.lock().map_err(io_err)?;
    Ok(file)
}

/// Writes through a sibling temp file and a rename, so a reader never sees a half-written
/// file. The contents are flushed to disk before the rename, so a crash can't leave the file
/// (which may be someone's `.zshrc`) empty. An existing file keeps its permissions.
pub fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    write_through_temp(path, contents.as_ref(), None)
}

/// Like [`write_atomic`], but the file is readable by its owner only, from the moment it
/// exists.
#[cfg(unix)]
pub fn write_private(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    write_through_temp(path, contents.as_ref(), Some(0o600))
}

fn write_through_temp(path: &Path, contents: &[u8], mode: Option<u32>) -> Result<()> {
    let io_err = |source| Error::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io_err)?;
    }
    let (tmp, mut file) = create_temp(path, mode).map_err(io_err)?;
    let written = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        match (mode, fs::metadata(path)) {
            // The process umask applies at creation, so set the mode exactly.
            #[cfg(unix)]
            (Some(mode), _) => {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
            }
            (_, Ok(meta)) => fs::set_permissions(&tmp, meta.permissions())?,
            _ => {}
        }
        fs::rename(&tmp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written.map_err(io_err)
}

/// The next temp name beside `path`: this process's id and a counter, so no two writers share one.
fn temp_candidate(path: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(
        ".envrouter-tmp.{}.{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    tmp.into()
}

/// A temp name beside `path` that nothing exists at, for a writer that can't open the file
/// itself (a child process fills it). Same names as [`write_atomic`]'s temp files.
pub fn unused_temp_name(path: &Path) -> PathBuf {
    loop {
        let tmp = temp_candidate(path);
        // Left by a crash of a process that had this id.
        // Any other error isn't "taken", and the writer reports it.
        if fs::symlink_metadata(&tmp).is_err() {
            return tmp;
        }
    }
}

/// A new file beside `path` that no other writer can have open. With one fixed temp name, the
/// CLI's `install` and the app's could share a file: the second `O_TRUNC` cut the first's
/// half-written shim, and a truncated shim breaks every agent launch.
fn create_temp(
    path: &Path,
    #[cfg_attr(
        not(unix),
        expect(unused_variables, reason = "a file mode is Unix's; Windows has ACLs")
    )]
    mode: Option<u32>,
) -> io::Result<(PathBuf, File)> {
    loop {
        let tmp = temp_candidate(path);
        let mut options = File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if let Some(mode) = mode {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(mode);
        }
        match options.open(&tmp) {
            Ok(file) => return Ok((tmp, file)),
            // Left by a crash of a process that had this id.
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
}

/// The ids of every Keychain secret the server library refers to.
pub fn secret_ids(config: &ConfigState) -> BTreeSet<&str> {
    secret_users(config).into_keys().collect()
}

/// Each secret the server library refers to, with the names of the servers that use it.
pub fn secret_users(config: &ConfigState) -> BTreeMap<&str, Vec<&str>> {
    let mut users: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, server) in &config.mcp_servers {
        for id in server.secret_ids() {
            users.entry(id).or_default().push(name);
        }
    }
    users
}

/// Every command at least one profile routes, by its variable or by handing it MCP servers.
/// Each gets a shim.
pub fn tool_names(config: &ConfigState) -> BTreeSet<&str> {
    let by_var = config.profiles.iter().flat_map(|profile| {
        profile
            .tools
            .keys()
            .filter(|name| profile.tool(name).is_some())
    });
    let any_servers = config.profiles.iter().any(|p| !p.mcp_servers.is_empty());
    let by_mcp = config
        .agents
        .iter()
        .filter(move |(_, agent)| any_servers && agent.mcp.is_some())
        .map(|(name, _)| name);
    by_var.chain(by_mcp).map(String::as_str).collect()
}

/// The folders configured tools are pointed at, with `~` expanded. The app creates any that
/// are missing, so a new profile's folder is there to sign in to, reveal and import from, and
/// an agent that refuses a missing config folder still starts.
pub fn tool_dirs(config: &ConfigState, home: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = config
        .profiles
        .iter()
        .flat_map(|profile| {
            profile
                .tools
                .keys()
                .filter_map(|name| profile.tool(name))
                .filter_map(|tool| tool_dir(&tool.path, home))
        })
        .collect();
    dirs.sort();
    dirs.dedup();
    dirs
}

/// The folder a tool's variable is set to, with `~` expanded, or `None` if it isn't one the
/// shim may apply. It must be absolute: a relative value would resolve against whatever
/// folder the tool happens to run in, and the tool would write its config there.
pub fn tool_dir(raw: &str, home: &Path) -> Option<PathBuf> {
    let dir = expand_home(raw.trim(), home);
    (dir.is_absolute() && !dir.components().any(|c| c == Component::ParentDir)).then_some(dir)
}

/// Expands a leading `~` to `home`, dropping repeated and trailing slashes after it.
pub fn expand_home(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest
            .split('/')
            .filter(|part| !part.is_empty())
            .fold(home.to_path_buf(), |acc, part| acc.join(part)),
        _ => PathBuf::from(path),
    }
}

/// The directory a trigger path matches, at and below. A trigger always covers its whole
/// subtree, so a trailing `/*` or `/**` is accepted and dropped. Any other `*` is rejected
/// rather than silently matched as a literal character.
pub fn trigger_base(raw: &str, home: &Path) -> Result<PathBuf> {
    let trimmed = raw.trim();
    let without_glob = ["/**", "/*"]
        .iter()
        .find_map(|suffix| trimmed.strip_suffix(suffix))
        .unwrap_or(trimmed);
    if without_glob.contains('*') {
        return Err(Error::Invalid(format!(
            "Trigger path \"{raw}\" has a wildcard EnvRouter can't match. Only a trailing /* is supported."
        )));
    }
    let base = expand_home(without_glob, home);
    if !base.is_absolute() {
        return Err(Error::Invalid(format!(
            "Trigger path \"{raw}\" must be absolute or start with ~."
        )));
    }
    // A working directory never contains `..`, so a trigger with one could never match.
    if base.components().any(|c| c == Component::ParentDir) {
        return Err(Error::Invalid(format!(
            "Trigger path \"{raw}\" can't contain \"..\"."
        )));
    }
    // Collecting components drops trailing separators and `.` segments.
    Ok(base.components().collect())
}

/// Rejects anything the shim can't apply safely: names that aren't valid command or
/// environment variable names, tool folders that aren't absolute, bad trigger paths, and a
/// folder claimed by two profiles.
pub fn validate(config: &ConfigState, home: &Path) -> Result<()> {
    // The id keys a profile everywhere: the folder its MCP files render into, the window's
    // merge, the card a folder check points at. Two profiles sharing one would hand one's
    // servers, and their secrets, to the other's folders. The window never shows an id, so the
    // fix is named in config.json.
    let mut ids: HashMap<&str, &Profile> = HashMap::new();
    for profile in &config.profiles {
        if profile.id.trim().is_empty() {
            return Err(Error::Invalid(format!(
                "Profile \"{}\" has no id. Give it one in config.json.",
                profile.name
            )));
        }
        if let Some(other) = ids.insert(&profile.id, profile) {
            return Err(Error::Invalid(format!(
                "Profiles \"{}\" and \"{}\" both have the id \"{}\". Give each its own id in config.json.",
                other.name, profile.name, profile.id
            )));
        }
    }
    let mut owners: HashMap<PathBuf, &Profile> = HashMap::new();
    for profile in &config.profiles {
        for (name, tool) in &profile.tools {
            if !is_command_name(name) {
                return Err(Error::Invalid(format!(
                    "\"{name}\" in profile \"{}\" isn't a valid command name.",
                    profile.name
                )));
            }
            if profile.tool(name).is_none() {
                continue;
            }
            if !is_env_var_name(&tool.env_var) {
                return Err(Error::Invalid(format!(
                    "\"{}\" in profile \"{}\" isn't a valid environment variable name.",
                    tool.env_var, profile.name
                )));
            }
            if tool_dir(&tool.path, home).is_none() {
                return Err(Error::Invalid(format!(
                    "The {name} folder \"{}\" in profile \"{}\" must be an absolute path or start with ~, without \"..\".",
                    tool.path.trim(),
                    profile.name
                )));
            }
        }
        validate_profile_mcp(config, profile)?;
        for raw in &profile.trigger_paths {
            let base = trigger_base(raw, home)?;
            // Compared as `resolve` compares them: through symlinks and letter case, two
            // spellings of one folder are still one folder.
            let folder = fs::canonicalize(&base).unwrap_or(base);
            // The same profile may name one folder twice; ids are unique by now.
            if let Some(other) = owners.insert(folder.clone(), profile) {
                if other.id != profile.id {
                    return Err(Error::Invalid(format!(
                        "{} is a trigger path in both \"{}\" and \"{}\". A folder can belong to only one profile.",
                        folder.display(),
                        other.name,
                        profile.name
                    )));
                }
            }
        }
    }
    for (name, server) in &config.mcp_servers {
        validate_server(name, server)?;
    }
    for (name, agent) in &config.agents {
        validate_agent(name, agent)?;
    }
    Ok(())
}

fn validate_profile_mcp(config: &ConfigState, profile: &Profile) -> Result<()> {
    if profile.mcp_servers.is_empty() {
        return Ok(());
    }
    // The id names the folder its rendered MCP files go in.
    if !is_file_name(&profile.id) {
        return Err(Error::Invalid(format!(
            "Profile \"{}\" has the id \"{}\", which can't name a folder. Use letters, digits, - and _.",
            profile.name, profile.id
        )));
    }
    for (server, using) in &profile.mcp_servers {
        if !config.mcp_servers.contains_key(server) {
            return Err(Error::Invalid(format!(
                "Profile \"{}\" uses the MCP server \"{server}\", which isn't in the server list.",
                profile.name
            )));
        }
        let keeper = config.agents.iter().find(|(_, agent)| {
            agent
                .mcp
                .as_ref()
                .is_some_and(|mcp| mcp.dialect.reserved_names().contains(&server.as_str()))
        });
        if let Some((command, _)) = keeper {
            return Err(Error::Invalid(format!(
                "MCP server \"{server}\" has a name {command} keeps for its own servers. Rename it."
            )));
        }
        if let Some(tool) = using.disabled_tools.iter().find(|t| !is_mcp_tool_name(t)) {
            return Err(Error::Invalid(format!(
                "\"{tool}\" in profile \"{}\" isn't a valid MCP tool name.",
                profile.name
            )));
        }
    }
    Ok(())
}

fn validate_server(name: &str, server: &McpServer) -> Result<()> {
    let invalid = |problem: String| Err(Error::Invalid(format!("MCP server \"{name}\" {problem}")));
    if !is_file_name(name) {
        return invalid("needs a name made of letters, digits, - and _.".into());
    }
    match server {
        McpServer::Stdio { command, env, .. } => {
            if command.trim().is_empty() {
                return invalid("needs a command to run.".into());
            }
            if let Some(key) = env.keys().find(|key| !is_env_var_name(key)) {
                return invalid(format!(
                    "sets \"{key}\", which isn't a valid environment variable name."
                ));
            }
        }
        McpServer::Http { url, headers }
        | McpServer::Sse { url, headers }
        | McpServer::Ws { url, headers } => {
            let (schemes, wording) = if matches!(server, McpServer::Ws { .. }) {
                (["wss://", "ws://"], "wss:// or ws://")
            } else {
                (["https://", "http://"], "https:// or http://")
            };
            let rest = schemes.iter().find_map(|scheme| url.strip_prefix(scheme));
            if rest.is_none_or(|rest| rest.trim().is_empty()) {
                return invalid(format!(
                    "has the URL \"{url}\". It must start with {wording}."
                ));
            }
            if let Some(key) = headers.keys().find(|key| !is_header_name(key)) {
                return invalid(format!("has a header named \"{key}\", which isn't valid."));
            }
        }
    }
    for value in server.values() {
        if let McpValue::Secret { secret } = value {
            if !is_secret_id(secret) {
                return invalid(format!(
                    "refers to a secret with a malformed id, \"{secret}\"."
                ));
            }
        }
    }
    Ok(())
}

fn validate_agent(name: &str, agent: &AgentDef) -> Result<()> {
    if !is_command_name(name) {
        return Err(Error::Invalid(format!(
            "\"{name}\" in the agent list isn't a valid command name."
        )));
    }
    if let Some(files) = &agent.mcp_files {
        // Joined onto folders; never a path that climbs out of one. The user file is a plain
        // name, a project file may sit in a subfolder (`.github/mcp.json`).
        let plain =
            |name: &str| !name.is_empty() && !name.contains('/') && name != "." && name != "..";
        // Split on `/` rather than through `components()`, which drops a `.` in the middle.
        let inside = |file: &str| {
            !file.is_empty()
                && !file.starts_with('/')
                && file.split('/').all(|part| part != "." && part != "..")
        };
        if !plain(&files.user_file)
            || !files.project_files.iter().all(|file| inside(file))
            || tool_dir(&files.default_dir, Path::new("/")).is_none()
        {
            return Err(Error::Invalid(format!(
                "The MCP file locations for {name} must be a file name in an absolute or ~ folder, and paths inside a project folder."
            )));
        }
    }
    let Some(mcp) = &agent.mcp else {
        return Ok(());
    };
    // One argument in the `--flag=` form, never a flag waiting for the next argument.
    let is_prefix = |arg: &str| {
        arg.starts_with('-')
            && arg.find('=').is_some_and(|eq| eq > 1)
            && !arg.contains(char::is_whitespace)
    };
    if mcp.dialect.loads_through_variable() {
        // Its disabled tools are filtered inside the file.
        if mcp.config_var.is_none() || mcp.config_arg.is_some() || mcp.deny_arg.is_some() {
            return Err(Error::Invalid(format!(
                "The MCP servers for {name} must be handed over in a variable, with no arguments."
            )));
        }
    } else {
        if mcp.config_var.is_some() {
            return Err(Error::Invalid(format!(
                "The MCP servers for {name} must be handed over in arguments, not a variable."
            )));
        }
        if !mcp.config_arg.as_deref().is_some_and(is_prefix)
            || mcp.deny_arg.as_deref().is_some_and(|a| !is_prefix(a))
        {
            return Err(Error::Invalid(format!(
                "The MCP arguments for {name} must each be one option of the form --flag=."
            )));
        }
    }
    // They're interpolated into the folder check's shell script.
    if !mcp
        .config_var
        .iter()
        .chain(&mcp.skip_if_set)
        .all(|var| is_env_var_name(var))
    {
        return Err(Error::Invalid(format!(
            "The MCP variables for {name} must be variable names."
        )));
    }
    // A relative path would be looked up in whatever folder the agent starts in.
    if mcp
        .skip_if_present
        .iter()
        .any(|path| !Path::new(path).is_absolute())
    {
        return Err(Error::Invalid(format!(
            "The files that turn MCP servers off for {name} must be absolute paths."
        )));
    }
    Ok(())
}

/// Letters, digits, `-` and `_`: safe as a file or folder name, and in Claude's
/// `mcp__<server>__<tool>` tool names.
pub fn is_file_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The characters MCP allows in a tool name.
pub fn is_mcp_tool_name(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Uppercase hex: it's part of the `ENVROUTER_SECRET_<ID>` variable name.
pub fn is_secret_id(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, 'A'..='F'))
}

fn is_header_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// ASCII letters, digits and `_`, not starting with a digit.
pub fn is_env_var_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Like an env var name, but `-` is allowed after the first character. This becomes a file
/// name in the shims directory and is interpolated into shell checks, so it stays strict.
pub fn is_command_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> PathBuf {
        PathBuf::from("/home/me")
    }

    fn profile(id: &str, triggers: &[&str], tool: Option<(&str, &str, &str)>) -> Profile {
        Profile {
            id: id.into(),
            name: id.into(),
            trigger_paths: triggers.iter().copied().map(String::from).collect(),
            tools: tool
                .into_iter()
                .map(|(name, env_var, path)| {
                    (
                        name.into(),
                        ToolConfig {
                            env_var: env_var.into(),
                            path: path.into(),
                        },
                    )
                })
                .collect(),
            ..Default::default()
        }
    }

    fn stdio(command: &str) -> McpServer {
        McpServer::Stdio {
            command: command.into(),
            args: Vec::new(),
            env: BTreeMap::new(),
        }
    }

    fn claude_agent() -> AgentDef {
        AgentDef {
            mcp: Some(McpInjection {
                dialect: McpDialect::Claude,
                config_arg: Some("--mcp-config=".into()),
                config_var: None,
                deny_arg: Some("--disallowedTools=".into()),
                skip_any_args: vec!["--strict-mcp-config".into()],
                skip_subcommands: vec!["plugin".into()],
                options_before_subcommand: None,
                skip_if_present: Vec::new(),
                skip_if_set: Vec::new(),
            }),
            ..Default::default()
        }
    }

    /// A config with one server, `github`, used by profile `a`.
    fn with_server(server: McpServer, disabled: &[&str]) -> ConfigState {
        let mut a = profile("a", &["~/dev"], None);
        a.mcp_servers.insert(
            "github".into(),
            McpUse {
                disabled_tools: disabled.iter().copied().map(String::from).collect(),
            },
        );
        ConfigState {
            profiles: vec![a],
            mcp_servers: BTreeMap::from([("github".into(), server)]),
            agents: BTreeMap::from([("claude".into(), claude_agent())]),
            ..Default::default()
        }
    }

    #[test]
    fn mcp_fields_have_the_wire_shape_the_window_uses() {
        let mut config = with_server(
            McpServer::Stdio {
                command: "npx".into(),
                args: vec![McpValue::Plain("-y".into())],
                env: BTreeMap::from([(
                    "GITHUB_TOKEN".into(),
                    McpValue::Secret {
                        secret: "7F3A".into(),
                    },
                )]),
            },
            &["delete_repo"],
        );
        config.mcp_servers.insert(
            "linear".into(),
            McpServer::Http {
                url: "https://mcp.linear.app/mcp".into(),
                headers: BTreeMap::new(),
            },
        );
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(
            json["mcpServers"]["github"],
            serde_json::json!({
                "transport": "stdio",
                "command": "npx",
                "args": ["-y"],
                "env": { "GITHUB_TOKEN": { "secret": "7F3A" } },
            })
        );
        assert_eq!(json["mcpServers"]["linear"]["transport"], "http");
        config.mcp_servers.insert(
            "live".into(),
            McpServer::Ws {
                url: "wss://example.com/socket".into(),
                headers: BTreeMap::new(),
            },
        );
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["mcpServers"]["live"]["transport"], "ws");
        assert_eq!(
            json["profiles"][0]["mcpServers"]["github"],
            serde_json::json!({ "disabledTools": ["delete_repo"] })
        );
        assert_eq!(
            json["agents"]["claude"]["mcp"],
            serde_json::json!({
                "dialect": "claude",
                "configArg": "--mcp-config=",
                "denyArg": "--disallowedTools=",
                "skipAnyArgs": ["--strict-mcp-config"],
                "skipSubcommands": ["plugin"],
                "optionsBeforeSubcommand": null,
                "skipIfPresent": [],
                "configVar": null,
                "skipIfSet": [],
            })
        );
        assert_eq!(serde_json::from_value::<ConfigState>(json).unwrap(), config);
    }

    #[test]
    fn save_keeps_every_field() {
        let dir = tempfile::tempdir().unwrap();
        let config = with_server(stdio("npx"), &[]);
        save(dir.path(), &config).unwrap();
        assert_eq!(load(dir.path()).unwrap().unwrap(), config);
    }

    #[test]
    fn load_reads_a_version_1_file_as_one_without_servers() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 1, "profiles": [{ "id": "a", "name": "A", "triggerPaths": ["~/dev"], "tools": {} }] }"#,
        )
        .unwrap();
        let config = load(dir.path()).unwrap().unwrap();
        assert!(config.mcp_servers.is_empty() && config.agents.is_empty());
        assert!(config.profiles[0].mcp_servers.is_empty());
        save(dir.path(), &config).unwrap();
        assert_eq!(load(dir.path()).unwrap().unwrap().version, CONFIG_VERSION);
    }

    #[test]
    fn load_reads_a_version_2_file_as_one_without_editor_hooks() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 2, "profiles": [], "agents": { "claude": { "mcp": null } } }"#,
        )
        .unwrap();
        let config = load(dir.path()).unwrap().unwrap();
        assert_eq!(config.agents["claude"].ide, None);
        let hook = IdeHook {
            setting: "claudeCode.claudeProcessWrapper".into(),
            extension: "anthropic.claude-code".into(),
        };
        let json = serde_json::to_value(&hook).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "setting": "claudeCode.claudeProcessWrapper", "extension": "anthropic.claude-code" })
        );
    }

    #[test]
    fn an_installed_copy_is_the_extension_id_then_a_version() {
        let hook = IdeHook {
            setting: "claudeCode.claudeProcessWrapper".into(),
            extension: "anthropic.claude-code".into(),
        };
        for name in [
            "anthropic.claude-code-2.1.89",
            "anthropic.claude-code-2.1.301-darwin-arm64",
        ] {
            assert!(hook.is_installed_copy(name), "{name}");
        }
        for name in [
            "anthropic.claude-code",
            "anthropic.claude-code-nightly-1.0.0",
            "anthropic.claude-code2-1.0.0",
            "other.anthropic.claude-code-1.0.0",
        ] {
            assert!(!hook.is_installed_copy(name), "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn save_writes_through_a_linked_config_file() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("dotfiles/envrouter.json");
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        fs::write(&real, "{}").unwrap();
        let link = dir.path().join(CONFIG_FILE);
        std::os::unix::fs::symlink(&real, &link).unwrap();

        save(dir.path(), &ConfigState::default()).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(load(dir.path()).unwrap(), Some(ConfigState::default()));
        assert!(fs::read_to_string(&real).unwrap().contains("\"version\""));
    }

    #[cfg(unix)]
    #[test]
    fn save_refuses_a_link_to_a_missing_config_file() {
        let dir = tempfile::tempdir().unwrap();
        let link = dir.path().join(CONFIG_FILE);
        std::os::unix::fs::symlink(dir.path().join("unmounted/envrouter.json"), &link).unwrap();

        let err = save(dir.path(), &ConfigState::default()).unwrap_err();
        assert!(
            err.to_string()
                .contains("links to a file that doesn't exist"),
            "{err}"
        );
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert!(!dir.path().join("unmounted").exists());
    }

    #[test]
    fn load_reads_a_version_3_file_as_one_without_skipped_subcommands() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 3, "profiles": [], "agents": { "claude": { "mcp": { "dialect": "claude", "configArg": "--mcp-config=", "skipAnyArgs": ["--strict-mcp-config"] } } } }"#,
        )
        .unwrap();
        let config = load(dir.path()).unwrap().unwrap();
        let mcp = config.agents["claude"].mcp.as_ref().unwrap();
        assert!(mcp.skip_subcommands.is_empty());
        assert_eq!(mcp.skip_any_args, ["--strict-mcp-config"]);
    }

    #[test]
    fn load_reads_a_version_4_file_as_one_without_skip_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 4, "profiles": [], "agents": { "claude": { "mcp": { "dialect": "claude", "configArg": "--mcp-config=", "skipSubcommands": ["plugin"] } } } }"#,
        )
        .unwrap();
        let config = load(dir.path()).unwrap().unwrap();
        let mcp = config.agents["claude"].mcp.as_ref().unwrap();
        assert!(mcp.skip_if_present.is_empty());
        assert_eq!(mcp.skip_subcommands, ["plugin"]);
    }

    #[test]
    fn load_reads_a_single_project_file_as_a_list() {
        let dir = tempfile::tempdir().unwrap();
        let files = |project_file: &str| {
            format!(
                r#"{{ "version": 5, "profiles": [], "agents": {{ "claude": {{ "mcpFiles": {{ "userFile": ".claude.json", "defaultDir": "~", "projectFile": {project_file} }} }} }} }}"#
            )
        };
        for (written, expected) in [(r#"".mcp.json""#, vec![".mcp.json"]), ("null", vec![])] {
            fs::write(dir.path().join(CONFIG_FILE), files(written)).unwrap();
            let config = load(dir.path()).unwrap().unwrap();
            assert_eq!(
                config.agents["claude"]
                    .mcp_files
                    .as_ref()
                    .unwrap()
                    .project_files,
                expected
            );
            save(dir.path(), &config).unwrap();
            let saved = fs::read_to_string(dir.path().join(CONFIG_FILE)).unwrap();
            assert!(saved.contains("projectFiles") && !saved.contains("\"projectFile\""));
        }
    }

    #[test]
    fn validate_takes_project_files_in_subfolders_only() {
        let with = |file: &str| {
            let mut config = with_server(stdio("npx"), &[]);
            config.agents.get_mut("claude").unwrap().mcp_files = Some(McpFiles {
                user_file: ".claude.json".into(),
                default_dir: "~".into(),
                project_files: vec![file.into()],
            });
            validate(&config, &home())
        };
        with(".github/mcp.json").unwrap();
        for file in ["../x", "/etc/x", "", "a/../b", "a/./b"] {
            assert!(with(file).is_err(), "{file}");
        }
    }

    #[test]
    fn validate_rejects_a_relative_skip_file() {
        let mut config = with_server(stdio("npx"), &[]);
        let mcp = config
            .agents
            .get_mut("claude")
            .unwrap()
            .mcp
            .as_mut()
            .unwrap();
        mcp.skip_if_present = vec!["/etc/claude-code/managed-mcp.json".into()];
        validate(&config, &home()).unwrap();
        let mcp = config
            .agents
            .get_mut("claude")
            .unwrap()
            .mcp
            .as_mut()
            .unwrap();
        mcp.skip_if_present = vec!["managed-mcp.json".into()];
        let err = validate(&config, &home()).unwrap_err().to_string();
        assert!(err.contains("must be absolute paths"), "{err}");
    }

    #[test]
    fn validate_accepts_a_well_formed_library() {
        validate(&with_server(stdio("npx"), &["delete_repo"]), &home()).unwrap();
        let sse = McpServer::Sse {
            url: "http://localhost:3000/sse".into(),
            headers: BTreeMap::from([(
                "Authorization".into(),
                McpValue::Secret {
                    secret: "00FF".into(),
                },
            )]),
        };
        validate(&with_server(sse, &[]), &home()).unwrap();
        let ws = McpServer::Ws {
            url: "wss://example.com/socket".into(),
            headers: BTreeMap::from([(
                "Authorization".into(),
                McpValue::Secret {
                    secret: "00FF".into(),
                },
            )]),
        };
        validate(&with_server(ws, &[]), &home()).unwrap();
    }

    #[test]
    fn validate_rejects_bad_servers() {
        let remote = |url: &str, header: &str| McpServer::Http {
            url: url.into(),
            headers: BTreeMap::from([(header.into(), McpValue::Plain("x".into()))]),
        };
        let bad = [
            stdio(" "),
            McpServer::Stdio {
                command: "npx".into(),
                args: Vec::new(),
                env: BTreeMap::from([("1BAD".into(), McpValue::Plain("x".into()))]),
            },
            McpServer::Stdio {
                command: "npx".into(),
                args: vec![McpValue::Secret {
                    secret: "not-hex".into(),
                }],
                env: BTreeMap::new(),
            },
            remote("ftp://example.com", "X-Ok"),
            remote("https://", "X-Ok"),
            remote("https://example.com", "Bad Header"),
            remote("wss://example.com", "X-Ok"),
            McpServer::Ws {
                url: "https://example.com".into(),
                headers: BTreeMap::new(),
            },
        ];
        for server in bad {
            assert!(
                validate(&with_server(server.clone(), &[]), &home()).is_err(),
                "{server:?}"
            );
        }
    }

    #[test]
    fn validate_rejects_bad_names_and_selections() {
        let mut bad_name = with_server(stdio("npx"), &[]);
        let server = bad_name.mcp_servers.remove("github").unwrap();
        bad_name.mcp_servers.insert("git hub".into(), server);
        bad_name.profiles[0].mcp_servers.clear();
        assert!(validate(&bad_name, &home()).is_err());

        let mut missing = with_server(stdio("npx"), &[]);
        missing.mcp_servers.clear();
        let err = validate(&missing, &home()).unwrap_err().to_string();
        assert!(err.contains("isn't in the server list"), "{err}");

        let bad_tool = with_server(stdio("npx"), &["delete repo"]);
        assert!(validate(&bad_tool, &home()).is_err());

        let mut bad_id = with_server(stdio("npx"), &[]);
        bad_id.profiles[0].id = "../a".into();
        assert!(validate(&bad_id, &home()).is_err());
        // The id only names a folder once the profile uses a server.
        bad_id.profiles[0].mcp_servers.clear();
        validate(&bad_id, &home()).unwrap();
    }

    /// Codex merges a server of the same name into its own `codex_apps` and `codex_tui`, so a
    /// library server named so is refused, but only while an agent with Codex's dialect is set up.
    #[test]
    fn validate_rejects_a_codex_reserved_name_while_codex_takes_servers() {
        let mut config = with_server(stdio("npx"), &[]);
        let server = config.mcp_servers.remove("github").unwrap();
        config.mcp_servers.insert("codex_apps".into(), server);
        let using = config.profiles[0].mcp_servers.remove("github").unwrap();
        config.profiles[0]
            .mcp_servers
            .insert("codex_apps".into(), using);
        validate(&config, &home()).unwrap();

        let mut codex = claude_agent();
        codex.mcp.as_mut().unwrap().dialect = McpDialect::Codex;
        config.agents.insert("codex".into(), codex);
        let err = validate(&config, &home()).unwrap_err().to_string();
        assert!(err.contains("codex keeps for its own servers"), "{err}");
    }

    /// Two profiles with one id rendered into one `mcp/<id>/` folder, the second winning, so the
    /// first profile's folders injected the second's servers and secrets.
    #[test]
    fn validate_rejects_duplicate_and_empty_profile_ids() {
        let mut config = with_server(stdio("npx"), &[]);
        let mut personal = config.profiles[0].clone();
        personal.name = "Personal".into();
        personal.trigger_paths = vec!["~/personal".into()];
        config.profiles.push(personal);
        let err = validate(&config, &home()).unwrap_err().to_string();
        assert!(err.contains("both have the id"), "{err}");
        // Without servers too: the id still keys the window's merge.
        for profile in &mut config.profiles {
            profile.mcp_servers.clear();
        }
        assert!(validate(&config, &home()).is_err());

        config.profiles[1].id = "personal".into();
        validate(&config, &home()).unwrap();

        config.profiles[1].id = " ".into();
        let err = validate(&config, &home()).unwrap_err().to_string();
        assert!(err.contains("has no id"), "{err}");
    }

    #[test]
    fn validate_rejects_bad_agent_flags() {
        for flag in ["--mcp-config", "mcp-config=", "-=", "--mcp config="] {
            let mut config = with_server(stdio("npx"), &[]);
            let agent = config.agents.get_mut("claude").unwrap();
            agent.mcp.as_mut().unwrap().config_arg = Some(flag.into());
            assert!(validate(&config, &home()).is_err(), "{flag}");
        }
    }

    #[test]
    fn validate_wants_one_way_to_hand_over_servers_and_real_variable_names() {
        let checked = |change: fn(&mut McpInjection)| {
            let mut config = with_server(stdio("npx"), &[]);
            let mcp = config
                .agents
                .get_mut("claude")
                .unwrap()
                .mcp
                .as_mut()
                .unwrap();
            change(mcp);
            validate(&config, &home())
        };
        // Qwen takes its servers in a variable, so it needs one.
        assert!(checked(|mcp| {
            mcp.dialect = McpDialect::Qwen;
            mcp.config_arg = None;
            mcp.deny_arg = None;
        })
        .is_err());
        assert!(checked(|mcp| mcp.config_var = Some("V".into())).is_err());
        assert!(checked(|mcp| mcp.skip_if_set = vec!["A B".into()]).is_err());
    }

    #[test]
    fn secret_ids_gathers_every_reference_in_the_library() {
        let mut config = with_server(
            McpServer::Stdio {
                command: "npx".into(),
                args: vec![McpValue::Secret {
                    secret: "AA".into(),
                }],
                env: BTreeMap::from([(
                    "TOKEN".into(),
                    McpValue::Secret {
                        secret: "BB".into(),
                    },
                )]),
            },
            &[],
        );
        config.mcp_servers.insert("plain".into(), stdio("npx"));
        assert_eq!(secret_ids(&config), BTreeSet::from(["AA", "BB"]));
    }

    #[test]
    fn tool_names_adds_mcp_agents_once_a_profile_uses_a_server() {
        let mut config = with_server(stdio("npx"), &[]);
        config.agents.insert("aider".into(), AgentDef::default());
        assert_eq!(tool_names(&config), BTreeSet::from(["claude"]));
        config.profiles[0].mcp_servers.clear();
        assert!(tool_names(&config).is_empty());
    }

    fn config(profiles: Vec<Profile>) -> ConfigState {
        ConfigState {
            profiles,
            ..Default::default()
        }
    }

    #[test]
    fn trigger_base_expands_home_and_drops_trailing_glob() {
        for raw in [
            "~/dev/work",
            "~/dev/work/",
            "~/dev/work/*",
            "~/dev/work/**",
            " ~/dev/work ",
        ] {
            assert_eq!(
                trigger_base(raw, &home()).unwrap(),
                PathBuf::from("/home/me/dev/work"),
                "{raw}"
            );
        }
        assert_eq!(trigger_base("~", &home()).unwrap(), home());
        assert_eq!(trigger_base("/", &home()).unwrap(), PathBuf::from("/"));
    }

    #[test]
    fn trigger_base_rejects_what_cannot_match() {
        for raw in [
            "~/dev/*/work",
            "~/dev/work*",
            "dev/work",
            "~user/dev",
            "/home/me/../x",
            "",
        ] {
            assert!(trigger_base(raw, &home()).is_err(), "{raw}");
        }
    }

    #[test]
    fn trigger_base_keeps_glob_characters_other_than_star_literal() {
        assert_eq!(
            trigger_base("~/[archive]/v?", &home()).unwrap(),
            PathBuf::from("/home/me/[archive]/v?")
        );
        // A backslash is an ordinary file name character here, not a separator.
        assert_eq!(
            trigger_base("~/a\\b", &home()).unwrap(),
            PathBuf::from("/home/me/a\\b")
        );
    }

    #[test]
    fn validate_rejects_a_folder_in_two_profiles_after_normalizing() {
        let config = config(vec![
            profile("a", &["~/dev"], None),
            profile("b", &["/home/me/dev/*"], None),
        ]);
        let err = validate(&config, &home()).unwrap_err().to_string();
        assert!(err.contains("\"a\" and \"b\""), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn validate_rejects_one_folder_spelled_two_ways() {
        let root = tempfile::tempdir().unwrap();
        let home = fs::canonicalize(root.path()).unwrap();
        fs::create_dir_all(home.join("dev/work")).unwrap();
        std::os::unix::fs::symlink(home.join("dev/work"), home.join("work")).unwrap();
        let config = config(vec![
            profile("a", &["~/dev/work"], None),
            profile("b", &["~/work"], None),
        ]);
        let err = validate(&config, &home).unwrap_err().to_string();
        assert!(err.contains("\"a\" and \"b\""), "{err}");
    }

    #[test]
    fn validate_allows_a_repeated_trigger_within_one_profile() {
        let config = config(vec![profile("a", &["~/dev", "~/dev/"], None)]);
        validate(&config, &home()).unwrap();
    }

    #[test]
    fn validate_checks_names_only_for_configured_tools() {
        let bad_var = config(vec![profile("a", &[], Some(("claude", "1BAD", "~/.c")))]);
        assert!(validate(&bad_var, &home()).is_err());

        let unconfigured = config(vec![profile("a", &[], Some(("claude", "", "")))]);
        validate(&unconfigured, &home()).unwrap();

        let bad_tool = config(vec![profile("a", &[], Some(("../claude", "X", "")))]);
        assert!(validate(&bad_tool, &home()).is_err());
    }

    #[test]
    fn validate_rejects_a_tool_folder_that_is_not_absolute() {
        for path in ["relative/dir", "./here", "~user/.c", "~/../elsewhere"] {
            let bad = config(vec![profile("a", &[], Some(("claude", "X", path)))]);
            let err = validate(&bad, &home()).unwrap_err().to_string();
            assert!(err.contains(path), "{path}: {err}");
        }
        for path in ["~/.c", "~", "/opt/claude", " ~/.c "] {
            let good = config(vec![profile("a", &[], Some(("claude", "X", path)))]);
            validate(&good, &home()).unwrap();
        }
    }

    #[test]
    fn tool_names_skips_unconfigured_tools() {
        let config = config(vec![
            profile("a", &[], Some(("claude", "CLAUDE_CONFIG_DIR", "~/.c"))),
            profile("b", &[], Some(("aider", "X", " "))),
        ]);
        assert_eq!(tool_names(&config), BTreeSet::from(["claude"]));
    }

    #[test]
    fn tool_dirs_expands_and_skips_unconfigured_tools() {
        let config = config(vec![
            profile("a", &[], Some(("copilot", "COPILOT_HOME", "~/.copilot-a"))),
            profile("b", &[], Some(("claude", "CLAUDE_CONFIG_DIR", " "))),
            profile("c", &[], Some(("copilot", "COPILOT_HOME", "~/.copilot-a"))),
        ]);
        assert_eq!(
            tool_dirs(&config, &home()),
            vec![PathBuf::from("/home/me/.copilot-a")]
        );
    }

    #[test]
    fn load_or_init_creates_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let envrouter = dir.path().join(".envrouter");
        assert_eq!(load_or_init(&envrouter).unwrap(), ConfigState::default());
        assert!(envrouter.join(CONFIG_FILE).exists());

        let config = config(vec![profile(
            "a",
            &["~/dev"],
            Some(("claude", "CLAUDE_CONFIG_DIR", "~/.c")),
        )]);
        save(&envrouter, &config).unwrap();
        assert_eq!(load_or_init(&envrouter).unwrap(), config);
    }

    #[test]
    fn load_reads_a_file_without_a_version_as_version_1() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CONFIG_FILE), r#"{ "profiles": [] }"#).unwrap();
        assert_eq!(load(dir.path()).unwrap().unwrap().version, 1);
    }

    #[test]
    fn load_refuses_a_newer_version() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 99, "profiles": [] }"#,
        )
        .unwrap();
        assert!(matches!(load(dir.path()), Err(Error::Invalid(_))));
        // A newer file this release can't parse reads as newer, not as malformed.
        fs::write(
            dir.path().join(CONFIG_FILE),
            r#"{ "version": 99, "mcpServers": { "x": { "transport": "carrier-pigeon", "url": "https://x" } } }"#,
        )
        .unwrap();
        assert!(matches!(load(dir.path()), Err(Error::Invalid(_))));
    }

    /// The window's `transports.json` is its copy of `McpDialect::takes`; the two can't drift.
    #[test]
    fn the_windows_transport_table_matches_what_each_dialect_takes() {
        let table: BTreeMap<String, Vec<String>> =
            serde_json::from_str(include_str!("../../../src/lib/transports.json")).unwrap();
        let url = || ("https://x".to_string(), BTreeMap::new());
        let servers = [
            McpServer::Stdio {
                command: "x".into(),
                args: Vec::new(),
                env: BTreeMap::new(),
            },
            McpServer::Http {
                url: url().0,
                headers: url().1,
            },
            McpServer::Sse {
                url: url().0,
                headers: url().1,
            },
            McpServer::Ws {
                url: url().0,
                headers: url().1,
            },
        ];
        let dialects = [
            ("claude", McpDialect::Claude),
            ("copilot", McpDialect::Copilot),
            ("codex", McpDialect::Codex),
            ("qwen", McpDialect::Qwen),
        ];
        assert_eq!(table.len(), dialects.len());
        for (key, dialect) in dialects {
            for server in &servers {
                let tag = serde_json::to_value(server).unwrap()["transport"]
                    .as_str()
                    .unwrap()
                    .to_string();
                assert_eq!(
                    dialect.takes(server),
                    table[key].contains(&tag),
                    "{key} and {tag}"
                );
            }
        }
    }

    #[test]
    fn load_or_init_refuses_to_overwrite_a_malformed_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CONFIG_FILE), "{ not json").unwrap();
        assert!(matches!(load_or_init(dir.path()), Err(Error::Json { .. })));
        assert_eq!(
            fs::read_to_string(dir.path().join(CONFIG_FILE)).unwrap(),
            "{ not json"
        );
    }

    /// Writers racing on one file (the CLI's `install` and the app's both writing the shim)
    /// each leave a whole file. With one shared temp name, a second writer's truncation cut the
    /// first's contents, and the rename installed what was left.
    #[test]
    fn write_atomic_from_racing_writers_leaves_one_whole_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("envrouter-shim");
        let writers: Vec<_> = (0..8u8)
            .map(|n| {
                let file = file.clone();
                std::thread::spawn(move || {
                    let contents = vec![b'a' + n; 1 << 20];
                    for _ in 0..20 {
                        write_atomic(&file, &contents).unwrap();
                    }
                })
            })
            .collect();
        for writer in writers {
            writer.join().unwrap();
        }
        let written = fs::read(&file).unwrap();
        assert_eq!(written.len(), 1 << 20);
        assert!(written.iter().all(|&b| b == written[0]));
        // No temp file is left behind.
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["envrouter-shim"]);
    }

    #[test]
    fn write_atomic_removes_its_temp_file_when_the_rename_fails() {
        let dir = tempfile::tempdir().unwrap();
        // A folder where the file should go: the rename fails.
        let target = dir.path().join("taken");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("inside"), "").unwrap();
        assert!(write_atomic(&target, "new").is_err());
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["taken"]);
    }

    #[cfg(unix)]
    #[test]
    fn write_atomic_keeps_existing_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("rc");
        fs::write(&file, "old").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        write_atomic(&file, "new").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
