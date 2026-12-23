//! What each agent's config folder holds, for a profile: instructions and their imports, then
//! each item by kind with its name, one-line description and flags. It reads by the registry's
//! descriptor, writes nothing, runs no agent, and never opens a login, however a link, an import
//! or a setting leads to one ([`Logins`]). Every agent is read on a thread of its own, so a slow
//! folder leaves the others listed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use envrouter_core::agents::{self, KnownAgent};
use envrouter_core::config::{self, ConfigState};
use envrouter_core::config_folder::{
    ConfigFolder, ConfigKind, ItemShape, Kind, Links, NameRule, ReadFiles, SettingKey,
};
use serde::Serialize;
use serde_json::Value;

use crate::commands::openable_file;
use crate::config_folder::{self, Budget, ConfigItem, LinkAt, Unread};
use crate::frontmatter::{self, one_line};

/// How many directory entries one agent's listing may take.
const MAX_ENTRIES: usize = 5_000;
/// How long before the caller gives up an agent's thread stops, to hand over what it has.
const MARGIN: Duration = Duration::from_millis(500);
const MAX_IMPORTS: usize = 100;
const FRONTMATTER_CAP: u64 = 64 * 1024;
const INSTRUCTIONS_CAP: u64 = 256 * 1024;
/// For TOML items and settings, which are read whole.
const WHOLE_CAP: u64 = 1024 * 1024;

const LOGIN: &str = "It leads to a login, so EnvRouter doesn't read it.";
const NOWHERE: &str = "the link leads nowhere";
const TOO_BIG: &str = "It's over 1 MB, so EnvRouter doesn't read it.";

/// One agent's config folder, for one profile.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentFolder {
    pub command: String,
    /// Absolute, or as typed when it can't be used.
    pub folder: String,
    /// The profile leaves the agent's variable unset, so this is the folder it uses by itself.
    pub is_default: bool,
    pub status: Status,
    /// Why it failed.
    pub problem: Option<String>,
    pub instructions: Vec<InstructionFile>,
    pub kinds: Vec<ConfigKindListing>,
    /// The settings file, when it can't be read.
    pub unread: Vec<Unread>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Listed,
    /// The folder isn't there. Folders every profile reads are still listed.
    Absent,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructionFile {
    pub name: String,
    pub path: String,
    pub target: Option<String>,
    pub state: InstructionState,
    pub problem: Option<String>,
    /// The file a click opens; none where `open_in_editor` would refuse it or it leads to a login.
    pub opens: Option<String>,
    pub imports: Vec<InstructionImport>,
    /// There are more imports than were followed.
    pub partial: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InstructionState {
    Loaded,
    /// The agent reads an earlier file instead.
    Shadowed,
    Empty,
    Missing,
    Unread,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructionImport {
    pub path: String,
    /// 1 for a file an instructions file imports itself.
    pub hop: u8,
    pub state: ImportState,
    pub problem: Option<String>,
    pub opens: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportState {
    Loaded,
    Missing,
    Unread,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigKindListing {
    pub kind: Kind,
    pub folders: Vec<KindFolder>,
}

/// One folder the agent looks in for a kind.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindFolder {
    pub path: String,
    pub target: Option<String>,
    pub scope: Scope,
    /// The setting that names it.
    pub setting: Option<String>,
    pub items: Vec<ConfigFolderItem>,
    pub unread: Vec<Unread>,
    pub partial: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    /// In the config folder.
    Own,
    /// Every profile reads it.
    Shared,
    /// Read only while the variable is unset.
    DefaultOnly,
    /// Named by a setting.
    Setting,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFolderItem {
    pub name: String,
    pub description: Option<String>,
    /// The item in its folder: the link, not its target.
    pub path: String,
    pub target: Option<String>,
    /// Where the agent got it, for one it fills in itself.
    pub from: Option<String>,
    /// Required fields it lacks.
    pub missing: Vec<String>,
    /// Set only where the agent is known to skip the item.
    pub skipped: Option<Skipped>,
    pub problem: Option<String>,
    pub opens: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Skipped {
    Fields,
    Link,
}

/// Every registry agent's folder, in registry order. `tools` is command to path as typed, a
/// profile's or an unsaved edit's; an agent without one lists its default folder. `saved` names
/// the other folders whose logins stay closed. Answers within `wait`.
pub fn list(
    home: &Path,
    saved: Option<&ConfigState>,
    tools: &BTreeMap<String, String>,
    wait: Duration,
) -> Vec<AgentFolder> {
    let start = Instant::now();
    let until = start + (wait - MARGIN.min(wait / 2));
    let deadline = start + wait;
    let registry = agents::known();
    let places = Arc::new(Places::of(home, &registry, saved, tools));
    let started: Vec<_> = registry
        .into_iter()
        .map(|agent| {
            let typed = tools
                .get(&agent.command)
                .map(|path| path.trim())
                .filter(|path| !path.is_empty());
            let is_default = typed.is_none();
            let raw = typed.unwrap_or(&agent.default_path).to_string();
            let Some(folder) = config::tool_dir(&raw, home) else {
                let problem =
                    format!("{raw} can't be used: give a full path, or one under ~, without `..`.");
                let failed = AgentFolder::failed(agent.command, raw, is_default, problem);
                return Err(Box::new(failed));
            };
            let command = agent.command.clone();
            let own = Known {
                folder: folder.clone(),
                config: Arc::new(agent.config),
            };
            let reader = Reader {
                home: home.to_path_buf(),
                logins: Logins {
                    own,
                    places: Arc::clone(&places),
                },
                budget: Budget {
                    entries: MAX_ENTRIES,
                    until,
                },
            };
            let receiver = start_read(&command, &folder, deadline, {
                let command = command.clone();
                move || reader.read(command, is_default)
            });
            Ok((command, folder, is_default, receiver))
        })
        .collect();
    started
        .into_iter()
        .map(|agent| match agent {
            Err(failed) => *failed,
            Ok((command, folder, is_default, receiver)) => receiver
                .and_then(|receiver| {
                    let left = deadline.saturating_duration_since(Instant::now());
                    receiver.recv_timeout(left).ok()
                })
                .unwrap_or_else(|| {
                    let folder = folder.display().to_string();
                    let problem = format!("{folder} didn't answer in time.");
                    AgentFolder::failed(command, folder, is_default, problem)
                }),
        })
        .collect()
}

impl AgentFolder {
    fn failed(command: String, folder: String, is_default: bool, problem: String) -> Self {
        Self {
            command,
            folder,
            is_default,
            status: Status::Failed,
            problem: Some(problem),
            instructions: Vec::new(),
            kinds: Vec::new(),
            unread: Vec::new(),
        }
    }
}

/// The reads under way, by agent and folder: alive while its thread is, and when its asker
/// gave up. One stuck in a system call can't be stopped, so no second one joins it.
type Running = BTreeMap<(String, PathBuf), (Weak<()>, Instant)>;
static RUNNING: Mutex<Running> = Mutex::new(BTreeMap::new());

/// Runs `work` on a thread of its own, or answers `None` while an earlier read of the same
/// folder is still going past its `overdue`.
fn start_read<T: Send + 'static>(
    command: &str,
    folder: &Path,
    overdue: Instant,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<Receiver<T>> {
    let alive = Arc::new(());
    {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        running.retain(|_, (thread, _)| thread.strong_count() > 0);
        let key = (command.to_string(), folder.to_path_buf());
        if running
            .get(&key)
            .is_some_and(|(_, overdue)| Instant::now() >= *overdue)
        {
            return None;
        }
        running.insert(key, (Arc::downgrade(&alive), overdue));
    }
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _alive = alive;
        // The asker may have gone.
        let _ = sender.send(work());
    });
    Some(receiver)
}

/// One agent's folder and its descriptor, for the logins in it.
struct Known {
    folder: PathBuf,
    config: Arc<ConfigFolder>,
}

impl Known {
    /// Whether the canonical path `real` is one of this folder's logins. Folders are matched by
    /// device and inode, so another spelling of one is still it.
    fn holds(&self, real: &Path) -> bool {
        let Some(folder) = identity(&self.folder) else {
            return false;
        };
        let inside = real.ancestors().any(|above| {
            identity(above) == Some(folder)
                && real
                    .strip_prefix(above)
                    .is_ok_and(|relative| self.config.is_credential(relative))
        });
        // A login that is itself a link resolves to somewhere else.
        inside
            || self
                .config
                .credentials
                .iter()
                .filter_map(|login| identity(&self.folder.join(login)))
                .any(|login| real.ancestors().any(|above| identity(above) == Some(login)))
    }
}

/// What a path is, however it's spelled; `None` when nothing is there.
fn identity(path: &Path) -> Option<(u64, u64)> {
    fs::metadata(path).ok().map(|meta| (meta.dev(), meta.ino()))
}

/// Every place a login can be.
struct Places {
    /// The folders asked for, every saved profile's and every default.
    folders: Vec<Known>,
    /// Logins outside every config folder: `~/.claude.json`, which sits beside `~/.claude`.
    files: Vec<PathBuf>,
}

impl Places {
    fn of(
        home: &Path,
        registry: &[KnownAgent],
        saved: Option<&ConfigState>,
        tools: &BTreeMap<String, String>,
    ) -> Self {
        let mut folders = Vec::new();
        let mut files = Vec::new();
        for agent in registry {
            let config = Arc::new(agent.config.clone());
            let profiles = saved.into_iter().flat_map(|saved| &saved.profiles);
            let paths = [Some(&agent.default_path), tools.get(&agent.command)]
                .into_iter()
                .flatten()
                .chain(profiles.filter_map(|p| p.tools.get(&agent.command).map(|t| &t.path)));
            for folder in paths.filter_map(|raw| config::tool_dir(raw, home)) {
                folders.push(Known {
                    folder,
                    config: Arc::clone(&config),
                });
            }
            if let Some(import) = &agent.def.mcp_files {
                if config.is_credential(Path::new(&import.user_file)) {
                    files.push(
                        config::expand_home(&import.default_dir, home).join(&import.user_file),
                    );
                }
            }
        }
        Self { folders, files }
    }
}

/// Where a path to open came from.
#[derive(Clone, Copy, PartialEq)]
enum Named {
    /// The descriptor, or a setting it reads: a place the agent keeps such files.
    ByLayout,
    /// The user's own text, an `@path` import, which can name any file.
    ByImport,
}

/// Asked before every open: items, instructions, imports and settings.
struct Logins {
    /// The folder being listed.
    own: Known,
    places: Arc<Places>,
}

/// Why a file isn't read.
enum Refused {
    Missing,
    Login,
    NotAFile,
    TooBig,
    Io(io::Error),
}

impl Refused {
    fn sentence(&self) -> String {
        match self {
            Self::Missing => NOWHERE.to_string(),
            Self::Login => LOGIN.to_string(),
            Self::NotAFile => "It isn't a file.".to_string(),
            Self::TooBig => TOO_BIG.to_string(),
            Self::Io(err) => err.to_string(),
        }
    }
}

impl From<io::Error> for Refused {
    fn from(err: io::Error) -> Self {
        // Below a file, as `@scope/name` can be, there is nothing either.
        if matches!(
            err.kind(),
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
        ) {
            Self::Missing
        } else {
            Self::Io(err)
        }
    }
}

impl Logins {
    /// The real path to open for `path`: a regular file that is no login.
    fn open(&self, path: &Path, named: Named) -> Result<PathBuf, Refused> {
        let real = fs::canonicalize(path)?;
        // A named pipe would block whoever opened it.
        if !fs::metadata(&real)?.is_file() {
            return Err(Refused::NotAFile);
        }
        // A file where the layout puts it, reached through no link below the folder, only needs
        // that folder's descriptor, so another profile's unreachable folder doesn't stall it.
        // Not when that profile's folder is inside this one: its logins are then in here too.
        let own = &self.own.folder;
        let plain = named == Named::ByLayout
            && !self
                .places
                .folders
                .iter()
                .any(|known| known.folder != *own && known.folder.starts_with(own))
            && path.strip_prefix(own).is_ok_and(|relative| {
                fs::canonicalize(own).is_ok_and(|own| own.join(relative) == real)
            });
        let held = self.own.holds(&real)
            || (!plain
                && (self.places.folders.iter().any(|known| known.holds(&real))
                    || self.places.files.iter().any(|file| {
                        identity(file).is_some() && identity(file) == identity(&real)
                    })));
        if held {
            return Err(Refused::Login);
        }
        Ok(real)
    }

    /// Up to `cap` bytes of `path`, its real path, and whether there was more.
    fn read(
        &self,
        path: &Path,
        named: Named,
        cap: u64,
    ) -> Result<(String, PathBuf, bool), Refused> {
        let real = self.open(path, named)?;
        let mut bytes = Vec::new();
        fs::File::open(&real)?
            .take(cap + 1)
            .read_to_end(&mut bytes)?;
        let more = bytes.len() as u64 > cap;
        bytes.truncate(usize::try_from(cap).unwrap_or(usize::MAX));
        Ok((String::from_utf8_lossy(&bytes).into_owned(), real, more))
    }
}

/// Reads one agent's folder.
struct Reader {
    home: PathBuf,
    logins: Logins,
    budget: Budget,
}

/// Following one instructions file's imports.
struct ImportWalk {
    hops: u8,
    /// Each file met, and the hop it was met at, which ends a loop.
    seen: HashMap<PathBuf, u8>,
    found: Vec<InstructionImport>,
    /// Stopped by the limit or the clock.
    partial: bool,
}

/// The settings files read so far.
#[derive(Default)]
struct Settings {
    files: BTreeMap<String, Value>,
    unread: Vec<Unread>,
}

impl Reader {
    fn read(mut self, command: String, is_default: bool) -> AgentFolder {
        let folder = self.logins.own.folder.clone();
        let shown = folder.display().to_string();
        let status = match fs::metadata(&folder) {
            Ok(meta) if meta.is_dir() => Status::Listed,
            Ok(_) => {
                let problem = format!("{shown} isn't a folder.");
                return AgentFolder::failed(command, shown, is_default, problem);
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Status::Absent,
            Err(err) => {
                let problem = format!("Couldn't read {shown}: {err}");
                return AgentFolder::failed(command, shown, is_default, problem);
            }
        };
        let descriptor = Arc::clone(&self.logins.own.config);
        let mut settings = Settings::default();
        let names = self.instruction_names(&descriptor, &mut settings);
        let instructions = self.instructions(&descriptor, &names);
        let kinds = descriptor
            .kinds
            .iter()
            .map(|kind| ConfigKindListing {
                kind: kind.kind,
                folders: self.kind_folders(kind, is_default, &mut settings),
            })
            .collect();
        AgentFolder {
            command,
            folder: shown,
            is_default,
            status,
            problem: None,
            instructions,
            kinds,
            unread: settings.unread,
        }
    }

    /// The text values of `setting`, one string or a list of them.
    fn setting(&self, setting: &SettingKey, settings: &mut Settings) -> Vec<String> {
        if !settings.files.contains_key(&setting.file) {
            let path = self.logins.own.folder.join(&setting.file);
            let parsed = match self.logins.read(&path, Named::ByLayout, WHOLE_CAP) {
                Ok((_, _, true)) => Err(Refused::TooBig.sentence()),
                Ok((text, ..)) => jsonc_parser::parse_to_serde_value::<Value>(
                    text.trim_start_matches('\u{feff}'),
                    &jsonc_parser::ParseOptions::default(),
                )
                .map_err(|_| "it isn't JSON EnvRouter can read".to_string()),
                // No file, rather than a link to none.
                Err(Refused::Missing) if fs::symlink_metadata(&path).is_err() => Ok(Value::Null),
                Err(refused) => Err(refused.sentence()),
            };
            let value = parsed.unwrap_or_else(|reason| {
                settings.unread.push(Unread::new(&path, reason));
                Value::Null
            });
            settings.files.insert(setting.file.clone(), value);
        }
        let value = setting
            .key
            .iter()
            .try_fold(&settings.files[&setting.file], |value, key| value.get(key));
        match value {
            Some(Value::String(one)) => vec![one.clone()],
            Some(Value::Array(many)) => many
                .iter()
                .filter_map(|one| one.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The names of the instructions files: the user's own from a setting, else the agent's.
    fn instruction_names(&self, descriptor: &ConfigFolder, settings: &mut Settings) -> Vec<String> {
        let instructions = &descriptor.instructions;
        let Some(setting) = &instructions.names_in else {
            return instructions.files.clone();
        };
        let (names, other): (Vec<String>, Vec<String>) = self
            .setting(setting, settings)
            .into_iter()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .partition(|name| {
                Path::new(name)
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            });
        if !other.is_empty() {
            settings.unread.push(Unread::new(
                &self.logins.own.folder.join(&setting.file),
                format!(
                    "{} names something that isn't a file in this folder",
                    setting.key.join(".")
                ),
            ));
        }
        if names.is_empty() {
            return instructions.files.clone();
        }
        let mut once = HashSet::new();
        names
            .into_iter()
            .filter(|name| once.insert(name.clone()))
            .collect()
    }

    fn opens(&self, path: &Path, named: Named) -> Option<String> {
        let real = self.logins.open(path, named).ok()?;
        let file = openable_file(&self.home, &real).ok()?;
        Some(file.display().to_string())
    }

    fn instructions(&self, descriptor: &ConfigFolder, names: &[String]) -> Vec<InstructionFile> {
        let rules = &descriptor.instructions;
        let mut loaded = false;
        names
            .iter()
            .map(|name| {
                let path = self.logins.own.folder.join(name);
                let mut file = InstructionFile {
                    name: one_line(name),
                    path: path.display().to_string(),
                    target: None,
                    state: InstructionState::Missing,
                    problem: None,
                    opens: None,
                    imports: Vec::new(),
                    partial: false,
                };
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    return file;
                };
                if meta.is_symlink() {
                    file.target = canonical_text(&path);
                }
                match self.logins.read(&path, Named::ByLayout, INSTRUCTIONS_CAP) {
                    Ok((text, real, _)) => {
                        file.opens = self.opens(&path, Named::ByLayout);
                        file.state = if text.trim_start_matches('\u{feff}').trim().is_empty() {
                            InstructionState::Empty
                        } else if loaded && rules.read == ReadFiles::First {
                            InstructionState::Shadowed
                        } else {
                            loaded = true;
                            if rules.import_hops > 0 {
                                let mut walk = ImportWalk {
                                    hops: rules.import_hops,
                                    seen: HashMap::from([(real.clone(), 0)]),
                                    found: Vec::new(),
                                    partial: false,
                                };
                                self.imports(&path, &real, &text, 1, &mut walk);
                                file.imports = walk.found;
                                file.partial = walk.partial;
                            }
                            InstructionState::Loaded
                        };
                    }
                    Err(refused) => {
                        file.state = InstructionState::Unread;
                        file.problem = Some(refused.sentence());
                    }
                }
                file
            })
            .collect()
    }

    /// The files the `@path` lines of `text` reach, depth first. It was read at `from`, which is
    /// `real` when no link leads there.
    fn imports(&self, from: &Path, real: &Path, text: &str, hop: u8, walk: &mut ImportWalk) {
        for written in import_paths(text) {
            if walk.found.len() >= MAX_IMPORTS || Instant::now() >= self.budget.until {
                walk.partial = true;
                return;
            }
            // Claude Code resolves a path against the file that holds it, and its docs don't say
            // which folder that is for a linked one: the link's, or else its target's.
            let resolve = |written: &str| -> PathBuf {
                let written = config::expand_home(written, &self.home);
                // `join` with an absolute path is that path.
                let beside = |file: &Path| -> PathBuf {
                    let base = file.parent().unwrap_or(file);
                    base.join(&written).components().collect()
                };
                let path = beside(from);
                if from != real && fs::symlink_metadata(&path).is_err() {
                    let by_target = beside(real);
                    if fs::symlink_metadata(&by_target).is_ok() {
                        return by_target;
                    }
                }
                path
            };
            let trimmed =
                written.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '"', '\'']);
            let as_written = resolve(&written);
            let (written, path) = if fs::symlink_metadata(&as_written).is_ok() {
                (written.as_str(), as_written)
            } else {
                (trimmed, resolve(trimmed))
            };
            // `@types/node` and `@name` are words, not files that have gone.
            let looks_like_a_file = ["~/", "/", "./", "../"]
                .iter()
                .any(|start| written.starts_with(start))
                || written.ends_with(".md");
            let mut import = InstructionImport {
                path: path.display().to_string(),
                hop,
                state: ImportState::Unread,
                problem: None,
                opens: None,
            };
            match self.logins.read(&path, Named::ByImport, INSTRUCTIONS_CAP) {
                Ok((text, real, _)) => {
                    // Met again nearer the top it's listed again: what it imports is in reach now.
                    if walk.seen.get(&real).is_some_and(|met| *met <= hop) {
                        continue;
                    }
                    walk.seen.insert(real.clone(), hop);
                    import.state = ImportState::Loaded;
                    import.opens = self.opens(&path, Named::ByImport);
                    walk.found.push(import);
                    if hop < walk.hops {
                        self.imports(&path, &real, &text, hop + 1, walk);
                    }
                    continue;
                }
                Err(Refused::Missing) if looks_like_a_file => import.state = ImportState::Missing,
                Err(Refused::Missing) => continue,
                Err(Refused::NotAFile) if !looks_like_a_file => continue,
                Err(refused) => import.problem = Some(refused.sentence()),
            }
            if walk.seen.insert(path, hop).is_none() {
                walk.found.push(import);
            }
        }
    }

    fn kind_folders(
        &mut self,
        kind: &ConfigKind,
        is_default: bool,
        settings: &mut Settings,
    ) -> Vec<KindFolder> {
        let own = self.logins.own.folder.join(&kind.dir);
        let mut folders = vec![self.kind_folder(&own, kind, Scope::Own, None)];
        let by_default = kind.also_in_default.iter().filter(|_| is_default);
        for (path, scope) in kind
            .also_in
            .iter()
            .map(|path| (path, Scope::Shared))
            .chain(by_default.map(|path| (path, Scope::DefaultOnly)))
        {
            let dir = config::expand_home(path, &self.home);
            folders.push(self.kind_folder(&dir, kind, scope, None));
        }
        let Some(setting) = &kind.dirs_in else {
            return folders;
        };
        let name = setting.key.join(".");
        for raw in self.setting(setting, settings) {
            let reason = match config::tool_dir(&raw, &self.home) {
                _ if raw.contains('$') => "it holds a $, which EnvRouter doesn't expand",
                None => "it isn't a full path, or one under ~, without `..`",
                Some(dir) => {
                    // One the agent reads anyway, or named twice, is listed once.
                    let same = |folder: &KindFolder| {
                        let listed = Path::new(&folder.path);
                        listed == dir
                            || (identity(&dir).is_some() && identity(&dir) == identity(listed))
                    };
                    if !folders.iter().any(same) {
                        folders.push(self.kind_folder(
                            &dir,
                            kind,
                            Scope::Setting,
                            Some(name.clone()),
                        ));
                    }
                    continue;
                }
            };
            folders.push(KindFolder {
                path: raw.clone(),
                target: None,
                scope: Scope::Setting,
                setting: Some(name.clone()),
                items: Vec::new(),
                unread: vec![Unread {
                    path: raw,
                    reason: reason.to_string(),
                }],
                partial: false,
            });
        }
        folders
    }

    fn kind_folder(
        &mut self,
        dir: &Path,
        kind: &ConfigKind,
        scope: Scope,
        setting: Option<String>,
    ) -> KindFolder {
        let linked = fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_symlink());
        let found = config_folder::items(dir, kind, &mut self.budget);
        let mut partial = found.partial;
        let mut items = Vec::new();
        for item in found.items {
            if Instant::now() >= self.budget.until {
                partial = true;
                break;
            }
            items.push(self.item(item, kind, linked));
        }
        KindFolder {
            path: dir.display().to_string(),
            target: linked.then(|| canonical_text(dir)).flatten(),
            scope,
            setting,
            items,
            unread: found.unread,
            partial,
        }
    }

    fn item(&self, item: ConfigItem, kind: &ConfigKind, folder_linked: bool) -> ConfigFolderItem {
        let file = match &kind.item {
            ItemShape::File(_) => item.path.clone(),
            ItemShape::Folder(marker) => item.path.join(marker),
        };
        let (fields, problem) = match self.fields(&file) {
            Ok(fields) => (fields, None),
            Err(problem) => (BTreeMap::new(), Some(problem)),
        };
        let field = |key: &str| {
            fields
                .get(key)
                .map(|value| one_line(value))
                .filter(|value| !value.is_empty())
        };
        let name = match &kind.name {
            NameRule::Path(_) => None,
            NameRule::Field => field("name"),
            NameRule::FieldOrTarget => field("name").or_else(|| {
                item.link?;
                let target = fs::canonicalize(&item.path).ok()?;
                Some(one_line(&target.file_name()?.to_string_lossy()))
            }),
        };
        // Nothing is known to be missing from a file that wasn't read.
        let missing: Vec<String> = kind
            .required
            .iter()
            .filter(|key| problem.is_none() && field(key).is_none())
            .cloned()
            .collect();
        let ignored = match item.link {
            Some(LinkAt::Item) => kind.links.item == Links::Ignored,
            Some(LinkAt::Marker) => kind.links.marker.unwrap_or(kind.links.item) == Links::Ignored,
            None => false,
        } || (folder_linked && kind.links.folder == Links::Ignored);
        let skipped = if ignored {
            Some(Skipped::Link)
        } else if kind.skips_without && !missing.is_empty() {
            Some(Skipped::Fields)
        } else {
            None
        };
        ConfigFolderItem {
            name: name.unwrap_or_else(|| one_line(&item.path_name)),
            description: field("description"),
            path: item.path.display().to_string(),
            target: match item.link {
                Some(LinkAt::Item) => canonical_text(&item.path),
                Some(LinkAt::Marker) => canonical_text(&file),
                None => None,
            },
            from: item.from,
            missing,
            skipped,
            problem,
            opens: self.opens(&file, Named::ByLayout),
        }
    }

    /// An item's text fields, or why they can't be had, always in EnvRouter's words: a parser's
    /// message can quote the file.
    fn fields(&self, file: &Path) -> Result<BTreeMap<String, String>, String> {
        let toml = file.extension().is_some_and(|ext| ext == "toml");
        let cap = if toml { WHOLE_CAP } else { FRONTMATTER_CAP };
        let (text, _, more) = self
            .logins
            .read(file, Named::ByLayout, cap)
            .map_err(|refused| refused.sentence())?;
        if !toml {
            return frontmatter::fields(&text)
                .map_err(|_| "Its frontmatter can't be read.".to_string());
        }
        if more {
            return Err(TOO_BIG.to_string());
        }
        let table: toml::Table = text
            .trim_start_matches('\u{feff}')
            .parse()
            .map_err(|_| "Its TOML can't be read.".to_string())?;
        Ok(table
            .into_iter()
            .filter_map(|(key, value)| Some((key, value.as_str()?.to_string())))
            .collect())
    }
}

fn canonical_text(path: &Path) -> Option<String> {
    let real = fs::canonicalize(path).ok()?;
    Some(real.display().to_string())
}

/// What follows each `@` that starts a line or follows a space, outside code blocks and spans.
/// `\ ` is a space in a path.
fn import_paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    // The character and length of the fence that opened the block we're in.
    let mut fence: Option<(char, usize)> = None;
    for line in text.lines() {
        let trimmed = line.trim_start_matches('\u{feff}').trim_start();
        let mark = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'));
        let run = mark.map_or(0, |mark| trimmed.chars().take_while(|c| *c == mark).count());
        if let Some((open, length)) = fence {
            if mark == Some(open) && run >= length && trimmed[run..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        // Backticks with more on the line are a code span, not a fence.
        if run >= 3 && !(mark == Some('`') && trimmed[run..].contains('`')) {
            fence = mark.map(|mark| (mark, run));
            continue;
        }
        line_imports(&trimmed.chars().collect::<Vec<_>>(), &mut paths);
    }
    paths
}

fn line_imports(line: &[char], paths: &mut Vec<String>) {
    let ticks = |at: usize| line[at..].iter().take_while(|c| **c == '`').count();
    let mut at = 0;
    while at < line.len() {
        if line[at] == '`' {
            // A span ends at a run of as many backticks; with none, they're just characters.
            let run = ticks(at);
            let mut end = at + run;
            while end < line.len() && ticks(end) != run {
                end += ticks(end).max(1);
            }
            at = if end < line.len() {
                end + run
            } else {
                at + run
            };
            continue;
        }
        if line[at] == '@' && (at == 0 || line[at - 1].is_whitespace()) {
            let mut path = String::new();
            at += 1;
            while at < line.len() && !line[at].is_whitespace() {
                if line[at] == '\\' && line.get(at + 1) == Some(&' ') {
                    at += 1;
                }
                path.push(line[at]);
                at += 1;
            }
            if !path.is_empty() {
                paths.push(path);
            }
            continue;
        }
        at += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    use envrouter_core::config::{Profile, ToolConfig};
    use serde_json::json;

    fn write(home: &Path, file: &str, text: &str) {
        let path = home.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn link(home: &Path, target: &str, at: &str) {
        fs::create_dir_all(home.join(at).parent().unwrap()).unwrap();
        symlink(home.join(target), home.join(at)).unwrap();
    }

    fn matter(name: &str, description: &str) -> String {
        format!("---\nname: {name}\ndescription: {description}\n---\n")
    }

    fn listed(
        home: &Path,
        saved: Option<&ConfigState>,
        command: &str,
        folder: Option<&str>,
    ) -> AgentFolder {
        let tools = folder
            .map(|folder| (command.to_string(), folder.to_string()))
            .into_iter()
            .collect();
        list(home, saved, &tools, Duration::from_secs(20))
            .into_iter()
            .find(|agent| agent.command == command)
            .unwrap()
    }

    fn folders(agent: &AgentFolder, kind: Kind) -> &[KindFolder] {
        &agent.kinds.iter().find(|k| k.kind == kind).unwrap().folders
    }

    fn item<'a>(agent: &'a AgentFolder, kind: Kind, name: &str) -> &'a ConfigFolderItem {
        folders(agent, kind)
            .iter()
            .flat_map(|folder| &folder.items)
            .find(|item| item.name == name)
            .unwrap_or_else(|| panic!("no {name} in {agent:#?}"))
    }

    fn names(folder: &KindFolder) -> Vec<&str> {
        folder.items.iter().map(|item| item.name.as_str()).collect()
    }

    #[test]
    fn claude_items_carry_their_names_and_flags() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        write(home, "c/skills/deploy/SKILL.md", &matter("ship", "Ship it"));
        write(home, "c/skills/synced/notes/SKILL.md", "no frontmatter");
        write(home, "c/agents/review.md", "---\nmodel: x\n---\n");
        write(home, "shared/lint/SKILL.md", &matter("lint", "Lint"));
        link(home, "shared/lint", "c/skills/lint");

        let claude = listed(home, None, "claude", Some("~/c"));
        assert_eq!(claude.status, Status::Listed);
        let deploy = item(&claude, Kind::Skills, "ship");
        assert_eq!(deploy.description.as_deref(), Some("Ship it"));
        assert_eq!(deploy.target, None);
        assert_eq!(
            deploy.opens.as_deref(),
            Some(&*home.join("c/skills/deploy/SKILL.md").display().to_string())
        );
        // Nothing says Claude skips a skill without them.
        let notes = item(&claude, Kind::Skills, "notes");
        assert_eq!(
            (notes.from.as_deref(), notes.skipped),
            (Some("claude.ai"), None)
        );
        let linked = item(&claude, Kind::Skills, "lint");
        assert_eq!(linked.target, canonical_text(&home.join("shared/lint")));
        let review = item(&claude, Kind::Agents, "review");
        assert_eq!(review.missing, ["name", "description"]);
        assert_eq!(review.skipped, Some(Skipped::Fields));
    }

    #[test]
    fn codex_names_a_linked_skill_and_reads_its_override_first() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        write(home, "shared/target/SKILL.md", &matter("", "d"));
        link(home, "shared/target", "c/skills/alias");
        write(home, "shared/SKILL.md", &matter("file-linked", "d"));
        link(home, "shared/SKILL.md", "c/skills/notes/SKILL.md");
        write(home, "c/AGENTS.override.md", "first");
        write(home, "c/AGENTS.md", "second");

        let codex = listed(home, None, "codex", Some("~/c"));
        assert_eq!(item(&codex, Kind::Skills, "target").skipped, None);
        assert_eq!(
            item(&codex, Kind::Skills, "file-linked").skipped,
            Some(Skipped::Link)
        );
        let states = |agent: &AgentFolder| -> Vec<InstructionState> {
            agent.instructions.iter().map(|file| file.state).collect()
        };
        assert_eq!(
            states(&codex),
            [InstructionState::Loaded, InstructionState::Shadowed]
        );
        write(home, "c/AGENTS.override.md", "\n");
        assert_eq!(
            states(&listed(home, None, "codex", Some("~/c"))),
            [InstructionState::Empty, InstructionState::Loaded]
        );
    }

    #[test]
    fn imports_are_followed_to_the_hop_limit_and_outside_code() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        write(
            home,
            "c/CLAUDE.md",
            "See @docs/a.md, `@code.md` and @types/node or @name.\n```\n@fenced.md\n```\n@./gone\n",
        );
        write(home, "c/code.md", "x");
        write(home, "c/fenced.md", "x");
        // Each imports the next, and the first again.
        write(home, "c/docs/a.md", "@b.md @../CLAUDE.md");
        write(home, "c/docs/b.md", "@c.md");
        write(home, "c/docs/c.md", "@d.md");
        write(home, "c/docs/d.md", "@e.md");
        write(home, "c/docs/e.md", "x");

        let claude = listed(home, None, "claude", Some("~/c"));
        let found: Vec<(String, u8, ImportState)> = claude.instructions[0]
            .imports
            .iter()
            .map(|import| {
                let path = Path::new(&import.path).strip_prefix(home).unwrap();
                (path.display().to_string(), import.hop, import.state)
            })
            .collect();
        let loaded = |path: &str, hop| (path.to_string(), hop, ImportState::Loaded);
        assert_eq!(
            found,
            [
                loaded("c/docs/a.md", 1),
                loaded("c/docs/b.md", 2),
                loaded("c/docs/c.md", 3),
                loaded("c/docs/d.md", 4),
                ("c/gone".to_string(), 1, ImportState::Missing),
            ]
        );
    }

    #[test]
    fn imports_of_a_linked_file_a_nearer_repeat_and_a_cut_off_list_are_told() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        // The file is a link: `style.md` is beside its target, `local.md` beside the link.
        write(
            home,
            "dotfiles/CLAUDE.md",
            "@style.md @local.md @a.md @d.md",
        );
        for (file, text) in [
            ("dotfiles/style.md", "x"),
            ("c/local.md", "x"),
            ("dotfiles/a.md", "@b.md"),
            ("dotfiles/b.md", "@c.md"),
            ("dotfiles/c.md", "@d.md"),
            // First met at the last hop, then again at the first, where `e.md` is in reach.
            ("dotfiles/d.md", "@e.md"),
            ("dotfiles/e.md", "x"),
        ] {
            write(home, file, text);
        }
        link(home, "dotfiles/CLAUDE.md", "c/CLAUDE.md");
        let claude = listed(home, None, "claude", Some("~/c"));
        let found: Vec<(&str, u8)> = claude.instructions[0]
            .imports
            .iter()
            .map(|import| {
                assert_eq!(import.state, ImportState::Loaded, "{import:?}");
                let name = Path::new(&import.path).file_name().unwrap();
                (name.to_str().unwrap(), import.hop)
            })
            .collect();
        assert_eq!(
            found,
            [
                ("style.md", 1),
                ("local.md", 1),
                ("a.md", 1),
                ("b.md", 2),
                ("c.md", 3),
                ("d.md", 4),
                ("d.md", 1),
                ("e.md", 2),
            ]
        );
        assert!(!claude.instructions[0].partial);

        let many: String = (0..=MAX_IMPORTS).map(|n| format!("@./{n}.md\n")).collect();
        write(home, "m/CLAUDE.md", &many);
        let claude = listed(home, None, "claude", Some("~/m"));
        assert_eq!(claude.instructions[0].imports.len(), MAX_IMPORTS);
        assert!(claude.instructions[0].partial);
    }

    #[test]
    fn a_login_is_never_read_through_a_link_or_an_import() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        // Were any of these read, its `@` line or its description would show.
        let secret = "---\ndescription: SECRET\n---\n@SECRET.md\n";
        write(home, "work/.credentials.json", secret);
        write(home, ".claude.json", secret);
        // A login of the listed folder that is itself a link.
        write(home, "dotfiles/creds", secret);
        link(home, "dotfiles/creds", "c/.credentials.json");
        link(home, "work/.credentials.json", "c/commands/stolen.md");
        // Another profile's folder, inside the listed one and reached through no link.
        write(home, "c/inner/.credentials.json", secret);
        write(
            home,
            "c/CLAUDE.md",
            "@../work/.credentials.json\n@~/.claude.json\n@~/dotfiles/creds\n@inner/.credentials.json\n",
        );
        let profile = |id: &str, folder: &str| Profile {
            id: id.into(),
            name: id.into(),
            trigger_paths: Vec::new(),
            tools: [(
                "claude".to_string(),
                ToolConfig {
                    env_var: "CLAUDE_CONFIG_DIR".into(),
                    path: folder.into(),
                },
            )]
            .into(),
            mcp_servers: BTreeMap::new(),
        };
        let saved = ConfigState {
            profiles: vec![profile("work", "~/work"), profile("inner", "~/c/inner")],
            ..ConfigState::default()
        };

        let claude = listed(home, Some(&saved), "claude", Some("~/c"));
        let imports = &claude.instructions[0].imports;
        assert_eq!(imports.len(), 4, "{imports:#?}");
        for import in imports {
            assert_eq!(import.problem.as_deref(), Some(LOGIN), "{import:?}");
            assert_eq!(import.opens, None);
        }
        let stolen = item(&claude, Kind::Commands, "stolen");
        assert_eq!(stolen.problem.as_deref(), Some(LOGIN));
        assert_eq!(stolen.opens, None);
        assert!(!format!("{claude:?}").contains("SECRET"), "{claude:#?}");
    }

    #[test]
    fn settings_name_more_folders_and_other_instructions() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        write(
            home,
            "q/settings.json",
            r#"{ // JSONC
              "context": { "fileName": ["TEAM.md", "TEAM.md", "../no.md"] },
              "skills": { "directories": ["~/more", "~/more/", "~/q/skills", "relative", "$HOME/x"] } }"#,
        );
        write(home, "q/TEAM.md", "team");
        write(home, "more/one/SKILL.md", &matter("one", "d"));
        write(
            home,
            "p/settings.json",
            r#"{ "skillDirectories": ["~/more"] }"#,
        );

        let qwen = listed(home, None, "qwen", Some("~/q"));
        let files: Vec<&str> = qwen.instructions.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(files, ["TEAM.md"]);
        assert_eq!(qwen.unread.len(), 1, "{:?}", qwen.unread);
        let configured: Vec<(&str, usize, usize)> = folders(&qwen, Kind::Skills)
            .iter()
            .filter(|folder| folder.scope == Scope::Setting)
            .map(|folder| {
                assert_eq!(folder.setting.as_deref(), Some("skills.directories"));
                (
                    folder.path.as_str(),
                    folder.items.len(),
                    folder.unread.len(),
                )
            })
            .collect();
        let more = home.join("more").display().to_string();
        assert_eq!(
            configured,
            [(more.as_str(), 1, 0), ("relative", 0, 1), ("$HOME/x", 0, 1)]
        );

        let copilot = listed(home, None, "copilot", Some("~/p"));
        let last = folders(&copilot, Kind::Skills).last().unwrap();
        assert_eq!(
            (last.setting.as_deref(), names(last)),
            (Some("skillDirectories"), vec!["one"])
        );
    }

    #[test]
    fn an_unset_agent_lists_its_default_folder() {
        let scratch = tempfile::tempdir().unwrap();
        let home = &fs::canonicalize(scratch.path()).unwrap();
        write(home, ".copilot/skills/own/SKILL.md", "x");
        write(home, ".agents/skills/shared/SKILL.md", "x");

        let copilot = listed(home, None, "copilot", None);
        assert!(copilot.is_default);
        assert_eq!(copilot.folder, home.join(".copilot").display().to_string());
        let found: Vec<(Scope, Vec<&str>)> = folders(&copilot, Kind::Skills)
            .iter()
            .map(|folder| (folder.scope, names(folder)))
            .collect();
        assert_eq!(
            found,
            [
                (Scope::Own, vec!["own"]),
                (Scope::DefaultOnly, vec!["shared"])
            ]
        );

        // Set, even to the same folder, the variable stops Copilot reading the shared one.
        let set = listed(home, None, "copilot", Some("~/.copilot"));
        assert_eq!(folders(&set, Kind::Skills).len(), 1);
        // A folder that isn't there still has what every profile reads.
        let codex = listed(home, None, "codex", Some("~/not-yet"));
        assert_eq!(codex.status, Status::Absent);
        assert_eq!(names(&folders(&codex, Kind::Skills)[1]), ["shared"]);
        let unusable = listed(home, None, "codex", Some("relative"));
        assert_eq!(
            (unusable.status, unusable.folder.as_str()),
            (Status::Failed, "relative")
        );
    }

    #[test]
    fn a_read_that_never_returns_is_not_started_twice() {
        let folder = tempfile::tempdir().unwrap();
        let (release, stuck) = mpsc::channel::<()>();
        let overdue = Instant::now() + Duration::from_millis(50);
        let first = start_read("claude", folder.path(), overdue, move || stuck.recv()).unwrap();
        assert!(first.recv_timeout(Duration::from_millis(60)).is_err());
        assert!(start_read("claude", folder.path(), overdue, || ()).is_none());
        // Once it ends, the folder is read again.
        release.send(()).unwrap();
        first.recv().unwrap().unwrap();
        while start_read("claude", folder.path(), overdue, || ()).is_none() {
            thread::yield_now();
        }
    }

    #[test]
    fn wire_format_matches_the_typescript_types() {
        let folder = AgentFolder {
            command: "claude".into(),
            folder: "/h/.claude".into(),
            is_default: true,
            status: Status::Listed,
            problem: None,
            instructions: vec![InstructionFile {
                name: "CLAUDE.md".into(),
                path: "/p".into(),
                target: None,
                state: InstructionState::Shadowed,
                problem: None,
                opens: None,
                imports: vec![InstructionImport {
                    path: "/i".into(),
                    hop: 1,
                    state: ImportState::Missing,
                    problem: None,
                    opens: None,
                }],
                partial: true,
            }],
            kinds: vec![ConfigKindListing {
                kind: Kind::OutputStyles,
                folders: vec![KindFolder {
                    path: "/k".into(),
                    target: None,
                    scope: Scope::DefaultOnly,
                    setting: None,
                    items: vec![ConfigFolderItem {
                        name: "n".into(),
                        description: None,
                        path: "/n".into(),
                        target: None,
                        from: None,
                        missing: vec!["name".into()],
                        skipped: Some(Skipped::Fields),
                        problem: None,
                        opens: None,
                    }],
                    unread: vec![Unread {
                        path: "/u".into(),
                        reason: "r".into(),
                    }],
                    partial: false,
                }],
            }],
            unread: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&folder).unwrap(),
            json!({
                "command": "claude", "folder": "/h/.claude", "isDefault": true, "status": "listed", "problem": null,
                "instructions": [{ "name": "CLAUDE.md", "path": "/p", "target": null, "state": "shadowed", "problem": null, "opens": null,
                    "imports": [{ "path": "/i", "hop": 1, "state": "missing", "problem": null, "opens": null }], "partial": true }],
                "kinds": [{ "kind": "outputStyles", "folders": [{ "path": "/k", "target": null, "scope": "defaultOnly", "setting": null,
                    "items": [{ "name": "n", "description": null, "path": "/n", "target": null, "from": null, "missing": ["name"],
                        "skipped": "fields", "problem": null, "opens": null }],
                    "unread": [{ "path": "/u", "reason": "r" }], "partial": false }] }],
                "unread": [],
            })
        );
    }
}
