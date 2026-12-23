//! Finds the items of one kind in an agent's config folder, by the registry's descriptor
//! (`envrouter_core::config_folder`). It reads folder entries and file types only, never a
//! file's contents (`config_listing` reads those).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use envrouter_core::config_folder::{ConfigKind, ItemShape, NameRule};
use serde::Serialize;

/// How many levels below a kind's folder an item can sit: Codex's own limit.
const MAX_DEPTH: usize = 6;

const NOWHERE: &str = "the link leads nowhere";

/// What a walk may still do: how many directory entries it may take, and until when.
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    pub entries: usize,
    pub until: Instant,
}

impl Budget {
    pub(crate) fn spent(&self) -> bool {
        self.entries == 0 || Instant::now() >= self.until
    }
}

/// What one walk found.
#[derive(Debug, Default)]
pub struct Found {
    /// In name order.
    pub items: Vec<ConfigItem>,
    /// The entries that couldn't be looked at; the walk went on past them.
    pub unread: Vec<Unread>,
    /// The budget ran out, so there may be more.
    pub partial: bool,
}

/// Something that couldn't be read, and why, in EnvRouter's words or the system's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unread {
    pub path: String,
    pub reason: String,
}

impl Unread {
    pub(crate) fn new(path: &Path, reason: String) -> Self {
        Self {
            path: path.display().to_string(),
            reason,
        }
    }
}

/// Where the link is that reaches an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkAt {
    /// The item, or a folder between it and the kind's folder.
    Item,
    /// Its marker file, whatever else is one.
    Marker,
}

/// One item found in a config folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigItem {
    /// The item in this folder: the link, not its target.
    pub path: PathBuf,
    /// Its name when the file gives none.
    pub path_name: String,
    /// The agent fills it itself, from here.
    pub from: Option<String>,
    /// The kind's folder being a link is for the caller to ask. Whatever this says, canonicalize
    /// a file before opening it: a link can lead to a login (`ConfigFolder::is_credential`).
    pub link: Option<LinkAt>,
}

/// The items of `kind` in `dir`, the kind's own folder, a shared one or a configured one; none
/// when it isn't there. Names starting with `.` are skipped. An entry that can't be looked at,
/// a broken link among them, goes to `unread`.
pub fn items(dir: &Path, kind: &ConfigKind, budget: &mut Budget) -> Found {
    let mut walk = Walk {
        kind,
        budget,
        open: Vec::new(),
        found: Found::default(),
    };
    match fs::canonicalize(dir) {
        Ok(canonical) => walk.enter(dir, canonical, &Below::default()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if fs::symlink_metadata(dir).is_ok() {
                walk.unread(dir, NOWHERE.to_string());
            }
        }
        Err(err) => walk.unread(dir, err.to_string()),
    }
    walk.found
}

/// What an entry takes from the folders above it, up to the kind's folder.
#[derive(Default)]
struct Below {
    names: Vec<String>,
    from: Option<String>,
    linked: bool,
}

struct Walk<'a> {
    kind: &'a ConfigKind,
    budget: &'a mut Budget,
    /// The canonical paths of the folders being read, so a link loop ends.
    open: Vec<PathBuf>,
    found: Found,
}

impl Walk<'_> {
    fn unread(&mut self, path: &Path, reason: String) {
        self.found.unread.push(Unread::new(path, reason));
    }

    fn enter(&mut self, dir: &Path, canonical: PathBuf, above: &Below) {
        let listing = match fs::read_dir(dir) {
            Ok(listing) => listing,
            Err(err) => return self.unread(dir, err.to_string()),
        };
        let mut entries = Vec::new();
        for entry in listing {
            if self.budget.spent() {
                self.found.partial = true;
                break;
            }
            self.budget.entries -= 1;
            match entry {
                Ok(entry) => entries.push(entry),
                Err(err) => self.unread(dir, err.to_string()),
            }
        }
        entries.sort_by_key(fs::DirEntry::file_name);
        self.open.push(canonical);
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                self.look(&entry, name, above);
            }
        }
        self.open.pop();
    }

    fn look(&mut self, entry: &fs::DirEntry, name: String, above: &Below) {
        let path = entry.path();
        let is_link = match entry.file_type() {
            Ok(kind) => kind.is_symlink(),
            Err(err) => return self.unread(&path, err.to_string()),
        };
        let meta = match fs::metadata(&path) {
            Ok(meta) => meta,
            // A link to nothing, or to itself: named if it could have been an item.
            Err(err) if is_link => {
                let could_be = match &self.kind.item {
                    ItemShape::File(suffix) => name.ends_with(suffix.as_str()),
                    ItemShape::Folder(_) => true,
                };
                if could_be {
                    let reason = if err.kind() == io::ErrorKind::NotFound {
                        NOWHERE.to_string()
                    } else {
                        err.to_string()
                    };
                    self.unread(&path, reason);
                }
                return;
            }
            // Just removed.
            Err(err) if err.kind() == io::ErrorKind::NotFound => return,
            Err(err) => return self.unread(&path, err.to_string()),
        };
        let from = above.from.clone().or_else(|| {
            let top = above.names.is_empty();
            self.kind
                .managed
                .iter()
                .find(|managed| top && managed.entry.eq_ignore_ascii_case(&name))
                .map(|managed| managed.from.clone())
        });
        let linked = above.linked || is_link;
        let mut marker_linked = false;
        let item = match &self.kind.item {
            ItemShape::File(suffix) => meta
                .is_file()
                .then(|| name.strip_suffix(suffix.as_str()))
                .flatten(),
            ItemShape::Folder(marker) if meta.is_dir() => {
                let marker = path.join(marker);
                marker_linked = marker.is_symlink();
                match fs::metadata(&marker) {
                    Ok(meta) => meta.is_file().then_some(name.as_str()),
                    Err(err) if err.kind() == io::ErrorKind::NotFound => {
                        if marker_linked {
                            self.unread(&marker, NOWHERE.to_string());
                        }
                        None
                    }
                    Err(err) => return self.unread(&path, err.to_string()),
                }
            }
            ItemShape::Folder(_) => None,
        };
        if let Some(own) = item {
            let path_name = match &self.kind.name {
                NameRule::Field | NameRule::FieldOrTarget => own.to_string(),
                NameRule::Path(separator) => above
                    .names
                    .iter()
                    .map(String::as_str)
                    .chain([own])
                    .collect::<Vec<_>>()
                    .join(separator),
            };
            let link = if marker_linked {
                Some(LinkAt::Marker)
            } else {
                linked.then_some(LinkAt::Item)
            };
            self.found.items.push(ConfigItem {
                path,
                path_name,
                from,
                link,
            });
        } else if meta.is_dir()
            && (self.kind.nested || from.is_some())
            && above.names.len() + 1 < MAX_DEPTH
        {
            match fs::canonicalize(&path) {
                Ok(canonical) if !self.open.contains(&canonical) => {
                    let mut names = above.names.clone();
                    names.push(name);
                    let below = Below {
                        names,
                        from,
                        linked,
                    };
                    self.enter(&path, canonical, &below);
                }
                Ok(_) => {}
                Err(err) => self.unread(&path, err.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::time::Duration;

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

    fn roomy() -> Budget {
        Budget {
            entries: 1000,
            until: Instant::now() + Duration::from_secs(60),
        }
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
                items(&folder.path().join(&kind.dir), kind, &mut roomy())
                    .items
                    .into_iter()
                    .map(|item| (kind.kind, item.path_name, item.from.is_some()))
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
        let found: Vec<(PathBuf, Option<LinkAt>)> = items(&skills, kind, &mut roomy())
            .items
            .into_iter()
            .map(|item| (item.path, item.link))
            .collect();
        assert_eq!(
            found,
            [
                (skills.join("deploy"), Some(LinkAt::Item)),
                (skills.join("group/lint"), None),
                (skills.join("notes"), Some(LinkAt::Marker)),
            ]
        );
    }

    #[test]
    fn a_broken_link_and_an_unreadable_folder_are_named_and_the_rest_is_listed() {
        let folder = tempfile::tempdir().unwrap();
        let commands = folder.path().join("commands");
        write(folder.path(), "commands/a-locked/x.md");
        write(folder.path(), "commands/z.md");
        symlink(folder.path().join("gone"), commands.join("broken.md")).unwrap();
        // It could never have been a command, so it isn't worth a line.
        symlink(folder.path().join("gone"), commands.join("notes.txt")).unwrap();
        let locked = commands.join("a-locked");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads it all the same, as in a container.
        let enforced = fs::read_dir(&locked).is_err();

        let claude = descriptor("claude");
        let kind = claude
            .kinds
            .iter()
            .find(|k| k.kind == Kind::Commands)
            .unwrap();
        let found = items(&commands, kind, &mut roomy());
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

        let unread: Vec<&str> = found.unread.iter().map(|u| u.path.as_str()).collect();
        let names: Vec<&str> = found.items.iter().map(|i| i.path_name.as_str()).collect();
        let broken = commands.join("broken.md").display().to_string();
        assert!(unread.contains(&broken.as_str()), "{unread:?}");
        if enforced {
            assert_eq!(unread, [locked.display().to_string(), broken]);
            assert_eq!(names, ["z"]);
        }
        assert!(!found.partial);
    }

    #[test]
    fn past_the_entry_budget_the_answer_is_partial() {
        let folder = tempfile::tempdir().unwrap();
        for file in ["a.md", "b.md", "c.md"] {
            write(folder.path(), file);
        }
        let claude = descriptor("claude");
        let mut budget = Budget {
            entries: 2,
            ..roomy()
        };
        let found = items(folder.path(), &claude.kinds[0], &mut budget);
        assert_eq!((found.items.len(), found.partial), (2, true));
    }
}
