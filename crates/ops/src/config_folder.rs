//! Finds the items of one kind in an agent's config folder, by the registry's descriptor
//! (`envrouter_core::config_folder`). It reads folder entries and file types only, never a
//! file's contents.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use envrouter_core::config_folder::{ConfigKind, ItemShape, NameRule};
use envrouter_core::{Error, Result};

/// How many levels below a kind's folder an item can sit: Codex's own limit.
const MAX_DEPTH: usize = 6;

/// One item found in a config folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigItem {
    /// The item in this folder: the link, not its target.
    pub path: PathBuf,
    /// Its name when the file gives none.
    pub path_name: String,
    /// The agent fills it itself.
    pub managed: bool,
    /// It, its marker file or a folder between it and the kind's folder is a link. The kind's
    /// folder being one is for the caller to ask. Whatever this says, canonicalize a file before
    /// opening it: a link can lead to a login (`ConfigFolder::is_credential`).
    pub linked: bool,
}

/// The items of `kind` in the config folder `folder`, in name order; none when the kind's
/// folder isn't there. Names starting with `.` are skipped, and so is a broken link.
pub fn items(folder: &Path, kind: &ConfigKind) -> Result<Vec<ConfigItem>> {
    let dir = folder.join(&kind.dir);
    let mut walk = Walk {
        kind,
        open: Vec::new(),
        found: Vec::new(),
    };
    match fs::canonicalize(&dir) {
        Ok(canonical) => walk.enter(&dir, canonical, &Below::default())?,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {}
        Err(source) => return Err(Error::Io { path: dir, source }),
    }
    Ok(walk.found)
}

/// What an entry takes from the folders above it, up to the kind's folder.
#[derive(Default)]
struct Below {
    names: Vec<String>,
    managed: bool,
    linked: bool,
}

struct Walk<'a> {
    kind: &'a ConfigKind,
    /// The canonical paths of the folders being read, so a link loop ends.
    open: Vec<PathBuf>,
    found: Vec<ConfigItem>,
}

impl Walk<'_> {
    fn enter(&mut self, dir: &Path, canonical: PathBuf, above: &Below) -> Result<()> {
        let io_err = |path: &Path| {
            let path = path.to_path_buf();
            move |source| Error::Io { path, source }
        };
        let mut entries = fs::read_dir(dir)
            .and_then(Iterator::collect::<io::Result<Vec<_>>>)
            .map_err(io_err(dir))?;
        entries.sort_by_key(fs::DirEntry::file_name);
        self.open.push(canonical);
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let is_link = entry.file_type().map_err(io_err(&path))?.is_symlink();
            let meta = match fs::metadata(&path) {
                Ok(meta) => meta,
                // A link to nothing, or to itself, isn't an item; nor is an entry just removed.
                Err(source) if is_link || source.kind() == io::ErrorKind::NotFound => continue,
                Err(source) => return Err(Error::Io { path, source }),
            };
            let managed = above.managed
                || (above.names.is_empty()
                    && self
                        .kind
                        .managed
                        .iter()
                        .any(|entry| entry.eq_ignore_ascii_case(&name)));
            let mut linked = above.linked || is_link;
            let item = match &self.kind.item {
                ItemShape::File(suffix) => meta
                    .is_file()
                    .then(|| name.strip_suffix(suffix.as_str()))
                    .flatten(),
                ItemShape::Folder(marker) => {
                    let marker = path.join(marker);
                    let is_item = meta.is_dir() && marker.is_file();
                    linked = linked || (is_item && marker.is_symlink());
                    is_item.then_some(name.as_str())
                }
            };
            if let Some(own) = item {
                let path_name = match &self.kind.name {
                    NameRule::Field => own.to_string(),
                    NameRule::Path(separator) => above
                        .names
                        .iter()
                        .map(String::as_str)
                        .chain([own])
                        .collect::<Vec<_>>()
                        .join(separator),
                };
                self.found.push(ConfigItem {
                    path,
                    path_name,
                    managed,
                    linked,
                });
            } else if meta.is_dir()
                && (self.kind.nested || managed)
                && above.names.len() + 1 < MAX_DEPTH
            {
                let canonical = fs::canonicalize(&path).map_err(io_err(&path))?;
                if !self.open.contains(&canonical) {
                    let mut names = above.names.clone();
                    names.push(name);
                    let below = Below {
                        names,
                        managed,
                        linked,
                    };
                    self.enter(&path, canonical, &below)?;
                }
            }
        }
        self.open.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    use envrouter_core::agents;
    use envrouter_core::config_folder::{ConfigFolder, Kind};

    fn descriptor(command: &str) -> ConfigFolder {
        agents::known()
            .into_iter()
            .find(|a| a.command == command)
            .unwrap()
            .config
    }

    fn write(folder: &Path, file: &str) {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    /// Everything `command`'s descriptor finds in a folder holding `files`.
    fn found(command: &str, files: &[&str]) -> Vec<(Kind, String, bool)> {
        let folder = tempfile::tempdir().unwrap();
        for file in files {
            write(folder.path(), file);
        }
        descriptor(command)
            .kinds
            .iter()
            .flat_map(|kind| {
                items(folder.path(), kind)
                    .unwrap()
                    .into_iter()
                    .map(|item| (kind.kind, item.path_name, item.managed))
            })
            .collect()
    }

    fn own(kind: Kind, name: &str) -> (Kind, String, bool) {
        (kind, name.to_string(), false)
    }

    #[test]
    fn finds_claudes_items_and_nothing_else() {
        let files = [
            "rules/team/style.md",
            "skills/deploy/SKILL.md",
            "skills/synced/notes/SKILL.md",
            "skills/.trash/old/SKILL.md",
            "skills/group/deep/SKILL.md",
            "commands/sub/nested.md",
            "agents/review/strict.md",
            "output-styles/terse.md",
            "output-styles/sub/x.md",
            ".credentials.json",
            "projects/p/session.jsonl",
        ];
        assert_eq!(
            found("claude", &files),
            [
                own(Kind::Rules, "team/style"),
                own(Kind::Skills, "deploy"),
                (Kind::Skills, "notes".to_string(), true),
                own(Kind::Commands, "sub:nested"),
                own(Kind::Agents, "strict"),
                own(Kind::OutputStyles, "terse"),
            ]
        );
    }

    #[test]
    fn finds_copilots_items_and_nothing_else() {
        let files = [
            "instructions/web/css.instructions.md",
            "instructions/readme.md",
            "skills/deploy/SKILL.md",
            "agents/team/review.agent.md",
            "agents/notes.md",
            "config.json",
        ];
        assert_eq!(
            found("copilot", &files),
            [
                own(Kind::Rules, "web/css"),
                own(Kind::Skills, "deploy"),
                own(Kind::Agents, "team--review"),
            ]
        );
    }

    #[test]
    fn finds_codexs_items_and_nothing_else() {
        let files = [
            "skills/deploy/SKILL.md",
            "skills/group/lint/SKILL.md",
            "skills/.system/x/SKILL.md",
            "agents/team/review.toml",
            "rules/default.rules",
            "auth.json",
        ];
        assert_eq!(
            found("codex", &files),
            [
                own(Kind::Skills, "deploy"),
                own(Kind::Skills, "lint"),
                own(Kind::Agents, "review"),
            ]
        );
    }

    #[test]
    fn finds_qwens_items_and_nothing_else() {
        let files = [
            "rules/style.md",
            "skills/deploy/SKILL.md",
            "commands/sub/nested.md",
            "commands/old.toml",
            "agents/review.md",
            "agents/sub/x.md",
            "output-styles/terse.md",
            "oauth_creds.json",
        ];
        assert_eq!(
            found("qwen", &files),
            [
                own(Kind::Rules, "style"),
                own(Kind::Skills, "deploy"),
                own(Kind::Commands, "sub:nested"),
                own(Kind::Agents, "review"),
                own(Kind::OutputStyles, "terse"),
            ]
        );
    }

    #[test]
    fn a_linked_item_is_found_at_the_links_path_and_a_link_loop_ends() {
        let folder = tempfile::tempdir().unwrap();
        let skills = folder.path().join("skills");
        write(folder.path(), "shared/SKILL.md");
        write(folder.path(), "skills/group/lint/SKILL.md");
        symlink(folder.path().join("shared"), skills.join("deploy")).unwrap();
        symlink(&skills, skills.join("group/back")).unwrap();
        symlink(folder.path().join("gone"), skills.join("broken")).unwrap();
        // A real folder whose `SKILL.md` is the link counts too: it could lead anywhere.
        fs::create_dir(skills.join("notes")).unwrap();
        symlink(
            folder.path().join("shared/SKILL.md"),
            skills.join("notes/SKILL.md"),
        )
        .unwrap();

        // Codex nests skills, so it is the descriptor that would follow the loop.
        let codex = descriptor("codex");
        let kind = codex.kinds.iter().find(|k| k.kind == Kind::Skills).unwrap();
        let found: Vec<(PathBuf, bool)> = items(folder.path(), kind)
            .unwrap()
            .into_iter()
            .map(|item| (item.path, item.linked))
            .collect();
        assert_eq!(
            found,
            [
                (skills.join("deploy"), true),
                (skills.join("group/lint"), false),
                (skills.join("notes"), true),
            ]
        );
    }
}
