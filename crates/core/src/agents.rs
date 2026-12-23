//! The coding agents EnvRouter knows, read from the registry the window builds its list from
//! (`src/lib/agents.json`), so the CLI can fill `config.agents` on a machine where the window
//! never saved (a server, a WSL distro). Nothing here branches on an agent's name: an entry is
//! data, the same data the window writes.

use std::collections::btree_map::Entry;
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::config::{AgentDef, ConfigState, IdeHook, LeadingOptions};
use crate::config_folder::ConfigFolder;

const REGISTRY: &str = include_str!("../../../src/lib/agents.json");

/// One registry entry. The window's display fields (`label`, `install`, `note`, `mark`) are
/// skipped; Rust needs only what goes into `config.agents`, the folder check's `loginOverrides`, and
/// the config folder's `config` and `defaultPath`. The same goes inside `ide`: its `note` is the
/// window's own line for the Editors popover, which `IdeHook` ignores, so never put
/// `deny_unknown_fields` on `IdeHook` (the CLI would fail to read this registry) and don't save the note.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownAgent {
    /// The command the shim stands in for, and the key in `Profile::tools` and `agents`.
    pub command: String,
    pub env_var: String,
    /// The `~`-based folder the agent uses when its variable is unset.
    pub default_path: String,
    /// Variables that, exported non-empty in a terminal, replace the login in the agent's routed
    /// folder, highest precedence first. Only the folder check reads them, from the registry this
    /// binary embeds, so they're never part of `config.agents` (or the config version).
    #[serde(default)]
    pub login_overrides: Vec<String>,
    /// What the agent's config folder holds. Required, so no agent ships without someone checking
    /// its folder. Read only from the registry this binary embeds, so it's never part of
    /// `config.agents` (or the config version).
    pub config: ConfigFolder,
    #[serde(flatten)]
    pub def: AgentDef,
}

/// Every agent in the registry, in its order.
pub fn known() -> Vec<KnownAgent> {
    serde_json::from_str(REGISTRY).expect("agents.json is checked by this module's tests")
}

/// The variables that replace `command`'s routed login when a terminal exports them, highest
/// precedence first; none for an agent the registry doesn't know or has no such data for.
pub fn login_overrides(command: &str) -> Vec<String> {
    known()
        .into_iter()
        .find(|agent| agent.command == command)
        .map_or_default(|agent| agent.login_overrides)
}

/// `config` with each registry agent it doesn't name yet added, for callers without the window.
/// An agent it already names keeps what it has: the window rewrites those from its own registry
/// on every save, and a CLI a release apart from the app mustn't undo that with its older (or
/// newer) copy. Except that it gains the registry's skip rules it lacks (`skipAnyArgs`,
/// `skipSubcommands`, `skipIfPresent`, `skipIfSet`): each only turns injection off for a run it would break,
/// and without this a machine with no window would never see one a release adds. The same goes
/// for the options it reads ahead of a subcommand (`optionsBeforeSubcommand`): a null one
/// becomes the registry's, and its lists gain the entries they lack. And in a config
/// saved before version 6, one named with no MCP descriptor gains the registry's: 0.9 saved Codex
/// without one, and a machine with no window would otherwise never hand Codex its servers. The
/// same goes for the files import reads (`mcpFiles`), which Codex's gained in version 6. A
/// version 6 config is left as it is, so a later release that drops an agent's descriptor isn't
/// undone by this CLI.
pub fn with_agents(mut config: ConfigState) -> ConfigState {
    let before_version_6 = config.version < 6;
    for agent in known() {
        match config.agents.entry(agent.command) {
            Entry::Vacant(entry) => {
                entry.insert(agent.def);
            }
            Entry::Occupied(mut entry) => {
                let ours = entry.get_mut();
                match (ours.mcp.as_mut(), agent.def.mcp) {
                    (Some(mcp), Some(known)) => {
                        add_missing(&mut mcp.skip_any_args, known.skip_any_args);
                        add_missing(&mut mcp.skip_subcommands, known.skip_subcommands);
                        add_missing(&mut mcp.skip_if_present, known.skip_if_present);
                        add_missing(&mut mcp.skip_if_set, known.skip_if_set);
                        if let Some(theirs) = known.options_before_subcommand {
                            let ours = mcp
                                .options_before_subcommand
                                .get_or_insert_with(LeadingOptions::default);
                            add_missing(&mut ours.take_one, theirs.take_one);
                            add_missing(&mut ours.take_many, theirs.take_many);
                        }
                    }
                    (None, Some(known)) if before_version_6 => ours.mcp = Some(known),
                    _ => {}
                }
                if before_version_6 && ours.mcp_files.is_none() {
                    ours.mcp_files = agent.def.mcp_files;
                }
            }
        }
    }
    config
}

/// The editor hook of each agent in `config.agents` that has one, keyed by command: how the
/// window's Editors… and the installed check recognise an agent's extension.
pub fn ide_hooks(config: &ConfigState) -> BTreeMap<String, IdeHook> {
    config
        .agents
        .iter()
        .filter_map(|(command, agent)| agent.ide.clone().map(|hook| (command.clone(), hook)))
        .collect()
}

fn add_missing(ours: &mut Vec<String>, theirs: Vec<String>) {
    for item in theirs {
        if !ours.contains(&item) {
            ours.push(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use crate::config::{is_command_name, is_env_var_name, validate, IdeHook, McpDialect};

    #[test]
    fn the_registry_parses_into_agent_defs() {
        let agents = known();
        assert!(!agents.is_empty());
        for agent in &agents {
            assert!(is_command_name(&agent.command), "{agent:?}");
            assert!(is_env_var_name(&agent.env_var), "{agent:?}");
            // They're interpolated into a shell script by the folder check.
            for name in &agent.login_overrides {
                assert!(is_env_var_name(name), "{agent:?}");
            }
        }
        // The key reaches Rust: a misnamed one would read as empty for every agent.
        assert!(agents.iter().any(|agent| !agent.login_overrides.is_empty()));
        // The window's registry data stays out of what's saved, so no config version is needed.
        let saved = serde_json::to_string(&with_agents(ConfigState::default())).unwrap();
        assert!(!saved.contains("loginOverrides") && !saved.contains("credentials"));
        // Saving validates the descriptors (the `=` in each flag among them), so these must pass.
        validate(
            &with_agents(ConfigState::default()),
            Path::new("/scratch/home"),
        )
        .unwrap();
        let claude = agents.iter().find(|a| a.command == "claude").unwrap();
        assert_eq!(
            claude.def.mcp.as_ref().map(|mcp| mcp.dialect),
            Some(McpDialect::Claude)
        );
        assert!(claude.def.ide.is_some());
    }

    /// The registry's `ide.note` is for the window alone: it must stay in the file and out of what
    /// Rust reads, so an `IdeHook` that refuses unknown fields fails here, not in the CLI.
    #[test]
    fn the_windows_note_on_an_editor_hook_is_ignored() {
        let raw: serde_json::Value = serde_json::from_str(REGISTRY).unwrap();
        let claude = raw
            .as_array()
            .unwrap()
            .iter()
            .find(|agent| agent["command"] == "claude")
            .unwrap();
        assert!(claude["ide"]["note"].is_string());

        let registry = known();
        let claude = registry.iter().find(|a| a.command == "claude").unwrap();
        assert_eq!(
            claude.def.ide.as_ref().map(|ide| ide.setting.as_str()),
            Some("claudeCode.claudeProcessWrapper")
        );
    }

    /// A machine with no window keeps the agents its config names, so a skip rule a release
    /// adds to the registry (version 5's `skipIfPresent`) would never reach it.
    #[test]
    fn adds_the_registrys_skip_rules_to_an_agent_already_named() {
        let registry = known();
        let claude = registry.iter().find(|a| a.command == "claude").unwrap();
        let known = claude.def.mcp.as_ref().unwrap();
        let mut old = claude.def.clone();
        let mcp = old.mcp.as_mut().unwrap();
        mcp.skip_if_present.clear();
        mcp.skip_subcommands = vec!["mine".into()];
        // Claude has no such rule, so Qwen's entry is the one to strip for it.
        let qwen = registry.iter().find(|a| a.command == "qwen").unwrap();
        let mut old_qwen = qwen.def.clone();
        old_qwen.mcp.as_mut().unwrap().skip_if_set.clear();
        let config = ConfigState {
            agents: [("claude".to_string(), old), ("qwen".to_string(), old_qwen)].into(),
            ..ConfigState::default()
        };

        let filled = with_agents(config);
        assert_eq!(filled.agents["qwen"], qwen.def);
        let mcp = filled.agents["claude"].mcp.as_ref().unwrap();
        assert_eq!(mcp.skip_if_present, known.skip_if_present);
        assert!(mcp
            .skip_if_present
            .iter()
            .any(|p| p.ends_with("managed-mcp.json")));
        // Its own entries stay, first, and nothing is listed twice.
        assert_eq!(mcp.skip_subcommands[0], "mine");
        assert_eq!(mcp.skip_subcommands[1..], known.skip_subcommands[..]);
        assert_eq!(with_agents(filled.clone()), filled);
    }

    /// Claude's subcommands that don't run with an option ahead of them, from a sweep of
    /// 2.1.309 and of `remote-control`'s aliases on 2.1.310 (the reasons are beside the
    /// registry's import in `src/lib/tools.ts`). Change this only after checking a current release.
    #[test]
    fn claude_skips_injection_for_the_subcommands_that_refuse_it() {
        let registry = known();
        let claude = registry.iter().find(|a| a.command == "claude").unwrap();
        // With an option ahead, these read as a prompt or refuse the option anyway: no stepping.
        assert_eq!(
            claude.def.mcp.as_ref().unwrap().options_before_subcommand,
            None
        );
        assert_eq!(
            claude.def.mcp.as_ref().unwrap().skip_subcommands,
            [
                "attach",
                "bridge",
                "daemon",
                "kill",
                "logs",
                "plugin",
                "plugins",
                "rc",
                "remote",
                "remote-control",
                "respawn",
                "rm",
                "self-hosted-runner",
                "stop",
                "sync",
            ]
        );
    }

    /// Codex's skipped subcommands and the options of its that take a value, from the 0.164.0
    /// source: `MultitoolCli` (`cli/src/main.rs`) reads a subcommand past its own options, which
    /// are `CliConfigOverrides` (`utils/cli/src/config_override.rs`), `FeatureToggles`,
    /// `InteractiveRemoteOptions` and `TuiCli` with its `SharedCliOptions`
    /// (`utils/cli/src/shared_options.rs`). Only `-i`/`--image` takes several words (`num_args =
    /// 1..`). Change this only after checking a current release.
    #[test]
    fn codex_finds_its_skipped_subcommands_past_the_options_that_take_a_value() {
        let registry = known();
        let codex = registry.iter().find(|a| a.command == "codex").unwrap();
        let mcp = codex.def.mcp.as_ref().unwrap();
        assert_eq!(
            mcp.skip_subcommands,
            ["archive", "delete", "queue", "remote-control", "unarchive"]
        );
        // The keys are camelCase in the registry; a misnamed one would read as empty.
        assert_eq!(
            mcp.options_before_subcommand,
            Some(LeadingOptions {
                take_one: [
                    "-c",
                    "--config",
                    "--enable",
                    "--disable",
                    "--remote",
                    "--remote-auth-token-env",
                    "-m",
                    "--model",
                    "--local-provider",
                    "-p",
                    "--profile",
                    "-s",
                    "--sandbox",
                    "-C",
                    "--cd",
                    "--add-dir",
                    "-a",
                    "--ask-for-approval",
                ]
                .map(String::from)
                .to_vec(),
                take_many: ["-i", "--image"].map(String::from).to_vec(),
            })
        );
    }

    /// The files and variables that turn Qwen's injection off: the variable EnvRouter sets replaces
    /// the admin's defaults file, or the user's own. Change these only after checking a release.
    #[test]
    fn qwen_skips_injection_where_its_variable_would_replace_a_file_of_someone_elses() {
        let registry = known();
        let qwen = registry.iter().find(|a| a.command == "qwen").unwrap();
        let mcp = qwen.def.mcp.as_ref().unwrap();
        assert_eq!(
            mcp.skip_if_present,
            [
                "/Library/Application Support/QwenCode/system-defaults.json",
                "/etc/qwen-code/system-defaults.json",
            ]
        );
        assert_eq!(
            mcp.skip_if_set,
            [
                "QWEN_CODE_SYSTEM_DEFAULTS_PATH",
                "QWEN_CODE_SYSTEM_SETTINGS_PATH",
            ]
        );
    }

    /// A config saved before version 7 has none, and one a release apart has its own: the CLI
    /// adds what the registry names and keeps the rest, so a machine with no window gets #187's fix.
    #[test]
    fn a_named_agent_gains_the_registrys_options_before_a_subcommand() {
        let registry = known();
        let codex = registry.iter().find(|a| a.command == "codex").unwrap();
        let theirs = codex
            .def
            .mcp
            .as_ref()
            .unwrap()
            .options_before_subcommand
            .clone()
            .unwrap();

        // A version 6 file, as 0.10 saved it: Codex named, with no such key.
        let v6 = crate::config::parse(
            Path::new("config.json"),
            br#"{ "version": 6, "agents": { "codex": { "mcp": { "dialect": "codex", "configArg": "--config=", "skipSubcommands": ["queue"] } } } }"#,
        )
        .unwrap();
        let mcp = v6.agents["codex"].mcp.as_ref().unwrap();
        assert_eq!(mcp.options_before_subcommand, None);
        let filled = with_agents(v6);
        assert_eq!(
            filled.agents["codex"]
                .mcp
                .as_ref()
                .unwrap()
                .options_before_subcommand,
            Some(theirs.clone())
        );

        // Its own entries stay first, the registry's follow, and nothing is listed twice.
        let mut mine = codex.def.clone();
        mine.mcp.as_mut().unwrap().options_before_subcommand = Some(LeadingOptions {
            take_one: vec!["--mine".into()],
            take_many: Vec::new(),
        });
        let merged = with_agents(ConfigState {
            agents: [("codex".to_string(), mine)].into(),
            ..ConfigState::default()
        });
        let options = merged.agents["codex"]
            .mcp
            .as_ref()
            .unwrap()
            .options_before_subcommand
            .as_ref()
            .unwrap();
        assert_eq!(options.take_one[0], "--mine");
        assert_eq!(options.take_one[1..], theirs.take_one[..]);
        assert_eq!(options.take_many, theirs.take_many);
        assert_eq!(with_agents(merged.clone()), merged);
    }

    /// 0.9 saved Codex with no `mcp` and no `mcpFiles`, and `with_agents` kept it, so a machine
    /// with no window never handed Codex its servers or imported its own. A config from version 6
    /// on keeps what it says, so a release that drops a descriptor isn't undone by an older CLI.
    #[test]
    fn a_config_before_version_6_gains_a_missing_descriptor_once() {
        let registry = known();
        let codex = registry.iter().find(|a| a.command == "codex").unwrap();
        assert!(codex.def.mcp.is_some() && codex.def.mcp_files.is_some());
        let old = AgentDef {
            mcp: None,
            mcp_files: None,
            ..codex.def.clone()
        };
        let current = ConfigState {
            agents: [("codex".to_string(), old)].into(),
            ..ConfigState::default()
        };
        let kept = with_agents(current.clone());
        assert_eq!(kept.agents["codex"].mcp, None);
        assert_eq!(kept.agents["codex"].mcp_files, None);

        let filled = with_agents(ConfigState {
            version: 5,
            ..current
        });
        assert_eq!(filled.agents["codex"].mcp, codex.def.mcp);
        assert_eq!(filled.agents["codex"].mcp_files, codex.def.mcp_files);
        assert_eq!(with_agents(filled.clone()), filled);
    }

    #[test]
    fn fills_missing_agents_and_keeps_every_one_already_named() {
        let mut config = ConfigState::default();
        let own = AgentDef {
            ide: Some(IdeHook {
                setting: "tool.wrapper".into(),
                extension: "me.tool".into(),
            }),
            ..AgentDef::default()
        };
        config.agents.insert("mytool".into(), own.clone());
        // What another release's window saved for a registry agent stays as it is.
        let mut saved = known()
            .into_iter()
            .find(|a| a.command == "claude")
            .unwrap()
            .def;
        saved.mcp.as_mut().unwrap().config_arg = Some("--other-config=".into());
        config.agents.insert("claude".into(), saved.clone());

        let filled = with_agents(config);
        for agent in known().into_iter().filter(|a| a.command != "claude") {
            assert_eq!(filled.agents.get(&agent.command), Some(&agent.def));
        }
        assert_eq!(filled.agents.get("claude"), Some(&saved));
        assert_eq!(filled.agents.get("mytool"), Some(&own));
        assert_eq!(filled.agents.len(), known().len() + 1);
        // Already filled, nothing changes, so callers can tell when to save.
        assert_eq!(with_agents(filled.clone()), filled);
    }
}
