//! What an agent's config folder holds, as the registry describes it (`config` in
//! `src/lib/agents.json`): the user's own files by kind, how an item of each kind is found and
//! named, the files mixed with secrets or trust, and the ones that hold a login. Anything a
//! descriptor doesn't list is left alone. `ops::config_folder` finds the items.

use std::path::{Component, Path};

use serde::Deserialize;

/// One agent's config folder. Every path in it is relative to the folder.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfigFolder {
    pub instructions: Instructions,
    pub kinds: Vec<ConfigKind>,
    /// Settings mixed with secrets or trust: read for named keys only, never linked, copied
    /// whole or written in place.
    pub mixed: Vec<String>,
    /// Files, or folders with all they hold, that are never opened.
    pub credentials: Vec<String>,
}

/// The files of global instructions the agent reads from its folder.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Instructions {
    pub files: Vec<String>,
    pub read: ReadFiles,
    /// How deep `@path` lines reach files anywhere on disk; 0: not at all.
    pub import_hops: u8,
    pub links: Links,
}

/// Which of [`Instructions::files`] the agent reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReadFiles {
    /// The first one that isn't empty.
    First,
    All,
}

/// One kind of item the user writes, and where the agent looks for it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfigKind {
    pub kind: Kind,
    pub dir: String,
    pub item: ItemShape,
    /// Items may sit in subfolders of `dir`.
    pub nested: bool,
    pub name: NameRule,
    /// Fields an item needs.
    pub required: Vec<String>,
    pub links: KindLinks,
    /// Entries at the top of `dir` that the agent fills itself.
    #[serde(default)]
    pub managed: Vec<String>,
    /// Folders every profile reads too, `~`-based.
    #[serde(default)]
    pub also_in: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Rules,
    Skills,
    Commands,
    Agents,
    OutputStyles,
}

/// What makes an entry of a kind's folder an item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemShape {
    /// A file whose name ends in this.
    File(String),
    /// A folder holding a file of this name.
    Folder(String),
}

/// How an item is named.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NameRule {
    /// By a field in its file, else by its own file or folder name.
    Field,
    /// By its path below the kind's folder, joined with this.
    Path(String),
}

/// Whether the agent follows a link: to the kind's whole folder, and to one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KindLinks {
    pub folder: Links,
    pub item: Links,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Links {
    /// The vendor's docs or source say so.
    Followed,
    /// The source shows the agent skips them.
    Ignored,
    /// Nobody has confirmed it.
    Unchecked,
}

impl ConfigFolder {
    /// Whether `relative`, a canonical path relative to the canonical config folder, is a login
    /// or lies inside a folder of them. Letter case is ignored, as a default macOS volume ignores
    /// it, and a path that isn't plainly inside the folder (`..`, a root) counts as one.
    pub fn is_credential(&self, relative: &Path) -> bool {
        let mut parts = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(part) => parts.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => return true,
            }
        }
        self.credentials.iter().any(|listed| {
            let mut parts = parts.iter();
            Path::new(listed).components().all(|wanted| {
                parts
                    .next()
                    .is_some_and(|part| part.eq_ignore_ascii_case(wanted.as_os_str()))
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents;

    #[test]
    fn every_registry_descriptor_keeps_its_paths_inside_the_folder_and_off_the_logins() {
        for agent in agents::known() {
            let config = &agent.config;
            let open: Vec<&String> = config
                .instructions
                .files
                .iter()
                .chain(config.kinds.iter().map(|kind| &kind.dir))
                .chain(&config.mixed)
                .collect();
            for path in open.iter().copied().chain(&config.credentials) {
                assert!(
                    !path.is_empty()
                        && Path::new(path)
                            .components()
                            .all(|c| matches!(c, Component::Normal(_))),
                    "{}: {path}",
                    agent.command
                );
            }
            for path in open {
                assert!(
                    !config.is_credential(Path::new(path)),
                    "{}: {path}",
                    agent.command
                );
            }
            for (index, kind) in config.kinds.iter().enumerate() {
                assert!(
                    !config.kinds[..index].iter().any(|k| k.kind == kind.kind),
                    "{}: {:?} twice",
                    agent.command,
                    kind.kind
                );
                assert!(
                    kind.also_in.iter().all(|path| path.starts_with("~/")),
                    "{}: {:?}",
                    agent.command,
                    kind.also_in
                );
            }
        }
    }

    #[test]
    fn a_login_is_known_in_any_letter_case_and_anywhere_inside_a_listed_folder() {
        let claude = agents::known()
            .into_iter()
            .find(|a| a.command == "claude")
            .unwrap()
            .config;
        for login in [
            ".Credentials.JSON",
            "backups/.claude.json.backup",
            "rules/../.claude.json",
        ] {
            assert!(claude.is_credential(Path::new(login)), "{login}");
        }
        assert!(!claude.is_credential(Path::new("backups-notes/a.md")));
    }
}
