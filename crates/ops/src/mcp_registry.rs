//! Looks servers up in the Official MCP Registry (registry.modelcontextprotocol.io), for the
//! Catalog's results below its curated entries. It runs only when the user asks (the window's
//! Search button, then each paused edit of the query while that view stays open), and never in
//! the shim, which stays off the network. It's the one request EnvRouter makes to a service the
//! user didn't set up: a server check reaches the user's own server, and a version lookup runs
//! the user's own npm.
//!
//! Facts it relies on, checked 2026-12-13 against the live API, its `openapi.yaml` and README:
//! - The API is frozen at v0.1 (2025-10-24) but the registry is still a preview: "Breaking
//!   changes or data resets may occur before general availability". So the page is read
//!   leniently, each entry on its own, and one that won't map is counted, never fatal.
//! - `search` matches a substring of the server's **name only**, not its description, and needs
//!   at least 3 characters after trimming (2 answers 422); EnvRouter also caps it at 200.
//! - Each item is `{ server, _meta: { "io.modelcontextprotocol.registry/official": { status } } }`
//!   with status `active | deprecated | deleted`; live entries carry `$schema` 2025-10-17 or
//!   2025-12-11, which this reads alike.
//! - Registry data is CC0 1.0 (Terms of Service §10). §6 asks for attribution without implying
//!   affiliation, which is the window's to word.
//!
//! An entry becomes one [`McpServer`]: a hosted streamable-HTTP remote first, then an npm, PyPI
//! or container package, then an SSE remote. Versions are pinned, and every secret value starts
//! empty: the window seals it for the secret store and lists what the user has to supply.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use envrouter_core::config::{is_env_var_name, McpServer, McpValue};
use envrouter_core::{Error, Result};
use reqwest::{StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const ENDPOINT: &str = "https://registry.modelcontextprotocol.io/v0.1/servers";
const HOST: &str = "registry.modelcontextprotocol.io";
const PAGE: &str = "30";
const TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// A page of 30 entries is tens of kilobytes; anything near this isn't a search answer.
const MAX_BODY: usize = 4 * 1024 * 1024;
const MIN_QUERY: usize = 3;
const MAX_QUERY: usize = 200;
const MAX_HINT: usize = 120;
const OFFICIAL: &str = "io.modelcontextprotocol.registry/official";
const NPM_REGISTRY: &str = "https://registry.npmjs.org";
const PYPI: &str = "https://pypi.org";

/// One page of results, in the window's wire format (`RegistrySearch` in `src/lib/types.ts`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrySearch {
    pub entries: Vec<RegistryEntry>,
    /// Entries EnvRouter can't add (a runner it doesn't know, an entry that won't parse). Deleted
    /// entries aren't counted: they aren't on offer at all.
    pub skipped: u32,
    /// More servers match than one page holds.
    pub more: bool,
}

/// One registry entry, mapped (`RegistryEntry` in `src/lib/types.ts`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryEntry {
    /// The registry's name, namespace included (`io.github.brave/brave-search-mcp-server`), so
    /// the publisher shows.
    pub registry_name: String,
    pub title: Option<String>,
    pub description: String,
    pub version: String,
    pub deprecated: bool,
    pub status_message: Option<String>,
    pub runner: Runner,
    pub server: McpServer,
    /// What the user has to supply before the server works.
    pub inputs: Vec<Input>,
    pub website_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Runner {
    Remote,
    Npm,
    Pypi,
    Oci,
}

/// A value the user has to supply. A secret one is empty in [`RegistryEntry::server`]; a plain
/// one holds what the registry gave, with any `{placeholder}` it couldn't fill left in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "field", rename_all = "camelCase")]
pub enum Input {
    Env {
        name: String,
        hint: String,
        secret: bool,
    },
    Header {
        name: String,
        hint: String,
        secret: bool,
    },
    /// `index` is the argument's position in the server's `args`.
    Arg {
        index: usize,
        hint: String,
        secret: bool,
    },
    /// The URL has a required part with no value.
    Url { hint: String },
}

/// Searches the registry for `query`. Sends the query and EnvRouter's version (as its
/// User-Agent), nothing else, and only when the user asks.
pub async fn search(query: &str) -> Result<RegistrySearch> {
    let url = request_url(query)?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .user_agent(concat!("EnvRouter/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|err| request_error(&err))?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|err| request_error(&err))?;
    if response.status() != StatusCode::OK {
        return Err(status_error(response.status()));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|err| request_error(&err))? {
        if body.len().saturating_add(chunk.len()) > MAX_BODY {
            return Err(Error::Network(
                "The Official MCP Registry sent more than a search answer should be (over 4 MiB)."
                    .into(),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    page_of(&body)
}

fn request_url(query: &str) -> Result<Url> {
    let query = query.trim();
    let length = query.chars().count();
    if length < MIN_QUERY {
        return Err(Error::Invalid(
            "Type at least 3 characters to search the Official MCP Registry.".into(),
        ));
    }
    if length > MAX_QUERY {
        return Err(Error::Invalid(
            "Type at most 200 characters to search the Official MCP Registry.".into(),
        ));
    }
    Url::parse_with_params(
        ENDPOINT,
        [("search", query), ("version", "latest"), ("limit", PAGE)],
    )
    .map_err(|err| Error::Invalid(format!("Couldn't build the registry's address: {err}.")))
}

fn status_error(status: StatusCode) -> Error {
    Error::Network(match status {
        StatusCode::TOO_MANY_REQUESTS => "The Official MCP Registry is limiting requests from this network. Try again in a minute.".into(),
        StatusCode::NOT_FOUND => "The Official MCP Registry no longer answers at its v0.1 address (its API is still a preview). A newer EnvRouter will follow it.".into(),
        other => format!(
            "The Official MCP Registry answered HTTP {}. The catalog's own servers still work.",
            other.as_u16()
        ),
    })
}

fn request_error(err: &reqwest::Error) -> Error {
    if err.is_timeout() {
        return Error::Network(format!(
            "{HOST} didn't answer within {} seconds.",
            TIMEOUT.as_secs()
        ));
    }
    // reqwest's own text is "error sending request for url (…)"; the cause underneath it says why.
    let mut cause: &dyn std::error::Error = err;
    while let Some(source) = cause.source() {
        cause = source;
    }
    Error::Network(format!("Couldn't reach {HOST}: {cause}."))
}

#[derive(Deserialize)]
struct Envelope {
    servers: Vec<Value>,
    #[serde(default)]
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metadata {
    #[serde(default)]
    next_cursor: Option<String>,
}

fn page_of(body: &[u8]) -> Result<RegistrySearch> {
    let envelope: Envelope = serde_json::from_slice(body).map_err(|_| {
        Error::Network(
            "The Official MCP Registry answered in a form this version of EnvRouter can't read."
                .into(),
        )
    })?;
    let mut page = RegistrySearch {
        entries: Vec::new(),
        skipped: 0,
        more: envelope
            .metadata
            .is_some_and(|metadata| metadata.next_cursor.is_some()),
    };
    for item in &envelope.servers {
        match entry_of(item) {
            Outcome::Entry(entry) => page.entries.push(*entry),
            Outcome::Deleted => {}
            Outcome::Skipped => page.skipped = page.skipped.saturating_add(1),
        }
    }
    Ok(page)
}

enum Outcome {
    Entry(Box<RegistryEntry>),
    /// Deleted, or a status this doesn't know: not on offer.
    Deleted,
    /// On offer, but not something EnvRouter can add.
    Skipped,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerJson {
    name: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: String,
    version: String,
    #[serde(default)]
    website_url: Option<String>,
    // Each read on its own, so a package of a kind this can't read doesn't spoil the entry.
    #[serde(default)]
    packages: Vec<Value>,
    #[serde(default)]
    remotes: Vec<Value>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Official {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    status_message: Option<String>,
}

/// An input in `server.json`: a value, its default, and the `{name}` variables it refers to.
#[derive(Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
struct Spec {
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    is_required: bool,
    #[serde(default)]
    is_secret: bool,
    #[serde(default)]
    value: Option<String>,
    #[serde(default)]
    default: Option<String>,
    #[serde(default)]
    placeholder: Option<String>,
    #[serde(default)]
    choices: Vec<String>,
    #[serde(default)]
    variables: BTreeMap<String, Spec>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ArgKind {
    Positional,
    Named,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Argument {
    #[serde(rename = "type")]
    kind: ArgKind,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    value_hint: Option<String>,
    #[serde(flatten)]
    spec: Spec,
}

#[derive(Deserialize)]
struct KeyValue {
    name: String,
    #[serde(flatten)]
    spec: Spec,
}

#[derive(Deserialize)]
struct Transport {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    registry_type: String,
    #[serde(default)]
    registry_base_url: Option<String>,
    identifier: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    transport: Option<Transport>,
    #[serde(default)]
    runtime_arguments: Vec<Argument>,
    #[serde(default)]
    package_arguments: Vec<Argument>,
    #[serde(default)]
    environment_variables: Vec<KeyValue>,
}

#[derive(Deserialize)]
struct Remote {
    #[serde(rename = "type")]
    kind: String,
    url: String,
    #[serde(default)]
    headers: Vec<KeyValue>,
    #[serde(default)]
    variables: BTreeMap<String, Spec>,
}

fn entry_of(item: &Value) -> Outcome {
    let official = item
        .get("_meta")
        .and_then(|meta| meta.get(OFFICIAL))
        .and_then(|official| Official::deserialize(official).ok())
        .unwrap_or_default();
    // No status at all reads as active: the list leaves deleted entries out unless asked.
    let deprecated = match official.status.as_deref() {
        None | Some("active") => false,
        Some("deprecated") => true,
        Some(_) => return Outcome::Deleted,
    };
    let Some(server) = item
        .get("server")
        .and_then(|server| ServerJson::deserialize(server).ok())
    else {
        return Outcome::Skipped;
    };
    let Some((runner, mapped, inputs)) = server_of(&server) else {
        return Outcome::Skipped;
    };
    Outcome::Entry(Box::new(RegistryEntry {
        registry_name: server.name,
        title: server.title.filter(|title| !title.trim().is_empty()),
        description: server.description,
        version: server.version,
        deprecated,
        status_message: official.status_message.filter(|m| !m.trim().is_empty()),
        runner,
        server: mapped,
        inputs,
        website_url: server.website_url,
    }))
}

/// The one server an entry offers, in order of preference: hosted streamable HTTP, npm, PyPI, a
/// container, then hosted SSE.
fn server_of(server: &ServerJson) -> Option<(Runner, McpServer, Vec<Input>)> {
    let remotes: Vec<Remote> = server
        .remotes
        .iter()
        .filter_map(|remote| Remote::deserialize(remote).ok())
        .collect();
    let packages: Vec<Package> = server
        .packages
        .iter()
        .filter_map(|package| Package::deserialize(package).ok())
        .collect();
    let remote_of = |kind: &str| {
        remotes
            .iter()
            .filter(|remote| remote.kind == kind)
            .find_map(|remote| map_remote(remote).map(|(s, i)| (Runner::Remote, s, i)))
    };
    let package_of = |kind: &str, runner: Runner| {
        packages
            .iter()
            .filter(|package| package.registry_type == kind)
            .find_map(|package| {
                map_package(package, runner, &server.version).map(|(s, i)| (runner, s, i))
            })
    };
    remote_of("streamable-http")
        .or_else(|| package_of("npm", Runner::Npm))
        .or_else(|| package_of("pypi", Runner::Pypi))
        .or_else(|| package_of("oci", Runner::Oci))
        .or_else(|| remote_of("sse"))
}

fn map_remote(remote: &Remote) -> Option<(McpServer, Vec<Input>)> {
    let url = fill(&remote.url, &remote.variables);
    // A secret can't be locked into part of a URL.
    if url.secret {
        return None;
    }
    let mut inputs = Vec::new();
    if url.missing_required || url.optional_unfilled {
        inputs.push(Input::Url {
            hint: clip(url.needs.unwrap_or_else(|| "The server's address".into())),
        });
    }
    let mut headers = BTreeMap::new();
    for header in &remote.headers {
        let resolved = resolve(&header.spec);
        let hint = hint_of(&header.spec, None, &resolved, &header.name);
        match kept(resolved) {
            Kept::Omit => {}
            Kept::Fixed(text) => {
                headers.insert(header.name.clone(), McpValue::Plain(text));
            }
            Kept::Needs { text, secret } => {
                headers.insert(header.name.clone(), McpValue::Plain(text));
                inputs.push(Input::Header {
                    name: header.name.clone(),
                    hint,
                    secret,
                });
            }
        }
    }
    let server = match remote.kind.as_str() {
        "streamable-http" => McpServer::Http {
            url: url.text,
            headers,
        },
        "sse" => McpServer::Sse {
            url: url.text,
            headers,
        },
        _ => return None,
    };
    Some((server, inputs))
}

fn map_package(
    package: &Package,
    runner: Runner,
    server_version: &str,
) -> Option<(McpServer, Vec<Input>)> {
    // A package that serves HTTP itself would need starting and connecting to; not offered.
    if package
        .transport
        .as_ref()
        .is_some_and(|transport| transport.kind != "stdio")
    {
        return None;
    }
    let base = package
        .registry_base_url
        .as_deref()
        .map(|url| url.trim_end_matches('/'));
    let version = package.version.as_deref().unwrap_or(server_version);
    if !is_exact_version(version) {
        return None;
    }
    let mut built = Built::default();
    let (command, container) = match runner {
        Runner::Npm => {
            if base.is_some_and(|url| url != NPM_REGISTRY) {
                return None;
            }
            built.plain("-y");
            ("npx", false)
        }
        Runner::Pypi => {
            if base.is_some_and(|url| url != PYPI) {
                return None;
            }
            ("uvx", false)
        }
        Runner::Oci => {
            for word in ["run", "--init", "-i", "--rm"] {
                built.plain(word);
            }
            ("docker", true)
        }
        Runner::Remote => return None,
    };
    built.arguments(&package.runtime_arguments, container)?;
    let mut passed = built.env.keys().cloned().collect::<BTreeSet<_>>();
    built.environment(&package.environment_variables)?;
    match runner {
        Runner::Oci => {
            // Docker reads each value from its own environment, so Copilot, which doesn't expand
            // arguments, still gets it to the container.
            let names: Vec<String> = built.env.keys().cloned().collect();
            for name in names {
                if passed.insert(name.clone()) {
                    built.plain("-e");
                    built.args.push(McpValue::Plain(name));
                }
            }
            built
                .args
                .push(McpValue::Plain(image(&package.identifier, version)));
        }
        _ => built
            .args
            .push(McpValue::Plain(format!("{}@{version}", package.identifier))),
    }
    built.arguments(&package.package_arguments, false)?;
    Some((
        McpServer::Stdio {
            command: command.into(),
            args: built.args,
            env: built.env,
        },
        built.inputs,
    ))
}

/// A version that names one release, so the pin holds: not `latest`, a range or a wildcard, and
/// one word. `v` may lead, as container tags often do.
fn is_exact_version(version: &str) -> bool {
    let number = version.strip_prefix('v').unwrap_or(version);
    number.starts_with(|c: char| c.is_ascii_digit())
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
        && !number
            .split(['.', '-', '+'])
            .any(|part| part.eq_ignore_ascii_case("x"))
}

/// A container image pinned to the entry's version, unless the identifier already names a tag or
/// a digest (GitHub's `ghcr.io/github/github-mcp-server:2.3.0` does).
fn image(identifier: &str, version: &str) -> String {
    let last = identifier.rsplit('/').next().unwrap_or(identifier);
    if last.contains(':') || identifier.contains('@') {
        identifier.into()
    } else {
        format!("{identifier}:{version}")
    }
}

#[derive(Default)]
struct Built {
    args: Vec<McpValue>,
    env: BTreeMap<String, McpValue>,
    inputs: Vec<Input>,
}

impl Built {
    fn plain(&mut self, word: &str) {
        self.args.push(McpValue::Plain(word.into()));
    }

    /// `None` when an argument can't be mapped, which skips the whole entry.
    fn arguments(&mut self, arguments: &[Argument], container: bool) -> Option<()> {
        for argument in arguments {
            match argument.kind {
                ArgKind::Positional => {
                    let resolved = resolve(&argument.spec);
                    let hint = hint_of(
                        &argument.spec,
                        argument.value_hint.as_deref(),
                        &resolved,
                        "a value",
                    );
                    self.value(kept(resolved), hint);
                }
                ArgKind::Named => {
                    let name = argument.name.as_deref().filter(|name| !name.is_empty())?;
                    if container && matches!(name, "-e" | "--env") {
                        if let Some((variable, spec)) = env_assignment(&argument.spec) {
                            self.container_env(variable, &spec)?;
                            continue;
                        }
                    }
                    let spec = &argument.spec;
                    // A flag: a name and no value to give it.
                    if spec.value.is_none()
                        && spec.default.is_none()
                        && argument.value_hint.is_none()
                    {
                        if spec.is_required {
                            self.plain(name);
                        }
                        continue;
                    }
                    let resolved = resolve(spec);
                    let hint = hint_of(spec, argument.value_hint.as_deref(), &resolved, name);
                    let kept = kept(resolved);
                    if !matches!(kept, Kept::Omit) {
                        // Two words: every parser takes that, while `-e=X` isn't safe for short flags.
                        self.plain(name);
                    }
                    self.value(kept, hint);
                }
            }
        }
        Some(())
    }

    fn value(&mut self, kept: Kept, hint: String) {
        match kept {
            Kept::Omit => {}
            Kept::Fixed(text) => self.args.push(McpValue::Plain(text)),
            Kept::Needs { text, secret } => {
                self.args.push(McpValue::Plain(text));
                self.inputs.push(Input::Arg {
                    index: self.args.len() - 1,
                    hint,
                    secret,
                });
            }
        }
    }

    /// A container's `-e NAME=<template>`: kept as it is when it's plain and filled, otherwise
    /// `-e NAME` with `NAME` in the environment, since Copilot doesn't expand arguments.
    fn container_env(&mut self, name: &str, spec: &Spec) -> Option<()> {
        if !is_env_var_name(name) {
            return None;
        }
        let resolved = resolve(spec);
        let hint = hint_of(spec, None, &resolved, name);
        match kept(resolved) {
            Kept::Omit => {}
            Kept::Fixed(text) => {
                self.plain("-e");
                self.args.push(McpValue::Plain(format!("{name}={text}")));
            }
            Kept::Needs { text, secret } => {
                self.plain("-e");
                self.plain(name);
                self.env.insert(name.into(), McpValue::Plain(text));
                self.inputs.push(Input::Env {
                    name: name.into(),
                    hint,
                    secret,
                });
            }
        }
        Some(())
    }

    fn environment(&mut self, variables: &[KeyValue]) -> Option<()> {
        for variable in variables {
            if !is_env_var_name(&variable.name) {
                return None;
            }
            let resolved = resolve(&variable.spec);
            let hint = hint_of(&variable.spec, None, &resolved, &variable.name);
            match kept(resolved) {
                Kept::Omit => {}
                Kept::Fixed(text) => {
                    self.env
                        .insert(variable.name.clone(), McpValue::Plain(text));
                }
                Kept::Needs { text, secret } => {
                    self.env
                        .insert(variable.name.clone(), McpValue::Plain(text));
                    self.inputs.push(Input::Env {
                        name: variable.name.clone(),
                        hint,
                        secret,
                    });
                }
            }
        }
        Some(())
    }
}

/// `NAME=<template>` in a named `-e` argument's value, as an input of its own that shares the
/// argument's variables.
fn env_assignment(spec: &Spec) -> Option<(&str, Spec)> {
    let (name, template) = spec.value.as_deref()?.split_once('=')?;
    Some((
        name,
        Spec {
            value: Some(template.into()),
            default: None,
            ..spec.clone()
        },
    ))
}

#[derive(Debug, Default, PartialEq)]
struct Filled {
    /// The template with each variable it could fill filled; a `{name}` it couldn't stays.
    text: String,
    /// The value, or a variable in it, is secret.
    secret: bool,
    /// A required value has none yet.
    missing_required: bool,
    /// An optional value has none, so whatever holds it is left out.
    optional_unfilled: bool,
    /// What the first variable that needs a value says about itself.
    needs: Option<String>,
    /// The value as the user has to type it whole: each variable that needs a value (a secret one
    /// always) as `<what it is>`, the rest as filled.
    shape: String,
    /// The template has text of its own, or a filled plain variable, besides what needs a value.
    fixed_text: bool,
}

/// Fills each `{name}` in `template` from its variable's `value`, else its `default`. A
/// `{name}` that names no variable is left as it is.
fn fill(template: &str, variables: &BTreeMap<String, Spec>) -> Filled {
    let mut filled = Filled::default();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        filled.fixed(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            filled.fixed(&rest[open..]);
            rest = "";
            break;
        };
        let name = &after[..close];
        let raw = &rest[open..open + close + 2];
        match variables.get(name) {
            Some(variable) => {
                filled.secret |= variable.is_secret;
                let value = variable.value.as_ref().or(variable.default.as_ref());
                match value {
                    Some(value) => filled.text.push_str(value),
                    None => {
                        if variable.is_required {
                            filled.missing_required = true;
                        } else {
                            filled.optional_unfilled = true;
                        }
                        filled.text.push_str(raw);
                    }
                }
                match value {
                    Some(value) if !variable.is_secret => {
                        filled.shape.push_str(value);
                        filled.fixed_text = true;
                    }
                    _ => {
                        let what = variable.description.as_deref().unwrap_or(name);
                        filled.shape.push('<');
                        filled.shape.push_str(what);
                        filled.shape.push('>');
                        filled.needs.get_or_insert_with(|| what.into());
                    }
                }
            }
            None => filled.fixed(raw),
        }
        rest = &after[close + 1..];
    }
    filled.fixed(rest);
    filled
}

impl Filled {
    /// Text the template holds itself, the same in the value and its shape.
    fn fixed(&mut self, text: &str) {
        self.text.push_str(text);
        self.shape.push_str(text);
        self.fixed_text |= !text.is_empty();
    }
}

/// An input's value, filled.
fn resolve(spec: &Spec) -> Filled {
    let mut filled = match spec.value.as_ref().or(spec.default.as_ref()) {
        Some(template) => fill(template, &spec.variables),
        None => Filled {
            missing_required: spec.is_required,
            optional_unfilled: !spec.is_required,
            ..Filled::default()
        },
    };
    filled.secret |= spec.is_secret;
    filled
}

enum Kept {
    /// Optional with no value: left out.
    Omit,
    Fixed(String),
    /// Kept, but the user has to supply it. A secret one is empty.
    Needs {
        text: String,
        secret: bool,
    },
}

fn kept(filled: Filled) -> Kept {
    if filled.optional_unfilled {
        Kept::Omit
    } else if filled.secret {
        Kept::Needs {
            text: String::new(),
            secret: true,
        }
    } else if filled.missing_required {
        Kept::Needs {
            text: filled.text,
            secret: false,
        }
    } else {
        Kept::Fixed(filled.text)
    }
}

/// What a row says the user needs to supply: the input's description, else its placeholder or
/// value hint, else what its variable says, else its name, with any choices after it.
fn hint_of(spec: &Spec, value_hint: Option<&str>, filled: &Filled, name: &str) -> String {
    // A secret is stored whole, so one with text of its own around what needs typing
    // (`Bearer {token}`) hints the whole value: the token alone would lose the `Bearer `.
    let shape = (filled.secret && filled.fixed_text && filled.needs.is_some())
        .then_some(filled.shape.as_str());
    let base = shape
        .or_else(|| {
            [
                spec.description.as_deref(),
                spec.placeholder.as_deref(),
                value_hint,
                filled.needs.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|text| !text.is_empty())
        })
        .unwrap_or(name);
    if spec.choices.is_empty() {
        clip(base.into())
    } else {
        clip(format!("{base} (one of {})", spec.choices.join(", ")))
    }
}

fn clip(text: String) -> String {
    if text.chars().count() <= MAX_HINT {
        return text;
    }
    let mut clipped: String = text.chars().take(MAX_HINT - 1).collect();
    clipped.push('…');
    clipped
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(server: &Value) -> RegistryEntry {
        match entry_of(&json!({ "server": server, "_meta": { OFFICIAL: { "status": "active" } } }))
        {
            Outcome::Entry(entry) => *entry,
            Outcome::Deleted => panic!("dropped: {server}"),
            Outcome::Skipped => panic!("skipped: {server}"),
        }
    }

    fn plain(words: &[&str]) -> Vec<McpValue> {
        words.iter().map(|w| McpValue::Plain((*w).into())).collect()
    }

    fn stdio(server: &McpServer) -> (&str, &[McpValue], &BTreeMap<String, McpValue>) {
        match server {
            McpServer::Stdio { command, args, env } => (command, args, env),
            other => panic!("not stdio: {other:?}"),
        }
    }

    /// The live Brave (npm) and GitHub (container) shapes, plus a PyPI one and an untagged image.
    #[test]
    fn the_runner_comes_from_the_registry_type_not_the_runtime_hint() {
        let brave = entry(&json!({
            "name": "io.github.brave/brave-search-mcp-server", "version": "2.2.0",
            "packages": [{
                "registryType": "npm", "registryBaseUrl": "https://registry.npmjs.org",
                "identifier": "@brave/brave-search-mcp-server", "version": "2.2.0",
                "runtimeHint": "bunx", "transport": { "type": "stdio" },
                "environmentVariables": [{ "name": "BRAVE_API_KEY", "description": "Your Brave Search API key", "isRequired": true, "isSecret": true }],
            }],
        }));
        assert_eq!(brave.runner, Runner::Npm);
        let (command, args, env) = stdio(&brave.server);
        assert_eq!(command, "npx");
        assert_eq!(args, plain(&["-y", "@brave/brave-search-mcp-server@2.2.0"]));
        assert_eq!(env["BRAVE_API_KEY"], McpValue::Plain(String::new()));
        assert_eq!(
            brave.inputs,
            [Input::Env {
                name: "BRAVE_API_KEY".into(),
                hint: "Your Brave Search API key".into(),
                secret: true
            }]
        );

        let pypi = entry(&json!({
            "name": "io.github.x/weather", "version": "0.4.1",
            "packages": [{ "registryType": "pypi", "identifier": "mcp-weather", "version": "0.4.1", "runtimeHint": "python", "transport": { "type": "stdio" } }],
        }));
        assert_eq!(stdio(&pypi.server).0, "uvx");
        assert_eq!(stdio(&pypi.server).1, plain(&["mcp-weather@0.4.1"]));

        let image = |identifier: &str| {
            let oci = entry(&json!({
                "name": "io.github.x/box", "version": "1.2.0",
                "packages": [{ "registryType": "oci", "identifier": identifier, "version": "1.2.0", "runtimeHint": "podman", "transport": { "type": "stdio" } }],
            }));
            assert_eq!(oci.runner, Runner::Oci);
            assert_eq!(stdio(&oci.server).0, "docker");
            stdio(&oci.server).1.to_vec()
        };
        assert_eq!(
            image("ghcr.io/github/github-mcp-server:2.3.0"),
            plain(&[
                "run",
                "--init",
                "-i",
                "--rm",
                "ghcr.io/github/github-mcp-server:2.3.0"
            ])
        );
        assert_eq!(
            image("example.com:5000/x/box"),
            plain(&[
                "run",
                "--init",
                "-i",
                "--rm",
                "example.com:5000/x/box:1.2.0"
            ])
        );
    }

    #[test]
    fn a_containers_secret_env_argument_becomes_an_environment_variable() {
        let github = entry(&json!({
            "name": "io.github.github/github-mcp-server", "version": "2.3.0",
            "packages": [{
                "registryType": "oci", "identifier": "ghcr.io/github/github-mcp-server:2.3.0",
                "transport": { "type": "stdio" },
                "runtimeArguments": [
                    { "type": "named", "name": "-e", "value": "GITHUB_PERSONAL_ACCESS_TOKEN={token}", "isRequired": true,
                      "variables": { "token": { "description": "Your GitHub personal access token", "isRequired": true, "isSecret": true } } },
                    { "type": "named", "name": "-e", "value": "GITHUB_HOST={host}",
                      "variables": { "host": { "description": "A GitHub Enterprise host" } } },
                ],
            }],
        }));
        let (_, args, env) = stdio(&github.server);
        assert_eq!(
            args,
            plain(&[
                "run",
                "--init",
                "-i",
                "--rm",
                "-e",
                "GITHUB_PERSONAL_ACCESS_TOKEN",
                "ghcr.io/github/github-mcp-server:2.3.0"
            ])
        );
        assert_eq!(
            env,
            &BTreeMap::from([(
                "GITHUB_PERSONAL_ACCESS_TOKEN".into(),
                McpValue::Plain(String::new())
            )])
        );
        assert_eq!(
            github.inputs,
            [Input::Env {
                name: "GITHUB_PERSONAL_ACCESS_TOKEN".into(),
                hint: "Your GitHub personal access token".into(),
                secret: true
            }]
        );
    }

    #[test]
    fn a_secret_in_any_other_argument_empties_it_and_hints_the_whole_value() {
        let server = entry(&json!({
            "name": "io.github.x/tool", "version": "1.0.0",
            "packages": [{
                "registryType": "npm", "identifier": "tool-mcp", "version": "1.0.0", "transport": { "type": "stdio" },
                "packageArguments": [{ "type": "named", "name": "--token", "value": "key-{key}",
                    "variables": { "key": { "description": "The API key", "isRequired": true, "isSecret": true } } }],
            }],
        }));
        assert_eq!(
            stdio(&server.server).1,
            plain(&["-y", "tool-mcp@1.0.0", "--token", ""])
        );
        assert_eq!(
            server.inputs,
            [Input::Arg {
                index: 3,
                hint: "key-<The API key>".into(),
                secret: true
            }]
        );
    }

    #[test]
    fn a_remote_fills_its_url_and_locks_a_secret_header() {
        let hosted = entry(&json!({
            "name": "com.example/hosted", "version": "1.0.0",
            "packages": [{ "registryType": "npm", "identifier": "hosted", "version": "1.0.0", "transport": { "type": "stdio" } }],
            "remotes": [{
                "type": "streamable-http", "url": "https://{region}.example.com/mcp",
                "variables": { "region": { "default": "eu", "choices": ["eu", "us"] } },
                "headers": [{ "name": "X-Api-Key", "description": "Your key", "isRequired": true, "isSecret": true }],
            }],
        }));
        assert_eq!(hosted.runner, Runner::Remote);
        assert_eq!(
            hosted.server,
            McpServer::Http {
                url: "https://eu.example.com/mcp".into(),
                headers: BTreeMap::from([("X-Api-Key".into(), McpValue::Plain(String::new()))]),
            }
        );
        assert_eq!(
            hosted.inputs,
            [Input::Header {
                name: "X-Api-Key".into(),
                hint: "Your key".into(),
                secret: true
            }]
        );

        let sse = entry(
            &json!({ "name": "com.example/old", "version": "1.0.0", "remotes": [{ "type": "sse", "url": "https://old.example.com/sse" }] }),
        );
        assert!(
            matches!(sse.server, McpServer::Sse { .. }),
            "{:?}",
            sse.server
        );
    }

    #[test]
    fn a_page_keeps_deprecated_drops_deleted_and_counts_what_it_cant_add() {
        let item = |name: &str, status: &str, server: Value| {
            let mut server = server;
            server["name"] = json!(name);
            server["version"] = json!("1.0.0");
            json!({ "server": server, "_meta": { OFFICIAL: { "status": status, "statusMessage": "Use the new one" } } })
        };
        let remote = json!({ "remotes": [{ "type": "streamable-http", "url": "https://x.example.com/mcp" }] });
        let body = json!({
            "servers": [
                item("a/kept", "active", remote.clone()),
                item("a/old", "deprecated", remote.clone()),
                item("a/gone", "deleted", remote),
                item("a/nuget", "active", json!({ "packages": [{ "registryType": "nuget", "identifier": "X", "version": "1", "transport": { "type": "stdio" } }] })),
                item("a/serves", "active", json!({ "packages": [{ "registryType": "npm", "identifier": "x", "version": "1", "transport": { "type": "streamable-http", "url": "http://localhost:3000" } }] })),
                item("a/secret-url", "active", json!({ "remotes": [{ "type": "streamable-http", "url": "https://x.example.com/{key}", "variables": { "key": { "isSecret": true, "isRequired": true } } }] })),
                { "server": { "name": "a/no-version" } },
                item("a/floating", "active", json!({ "packages": [{ "registryType": "npm", "identifier": "x", "version": "latest", "transport": { "type": "stdio" } }] })),
            ],
            "metadata": { "nextCursor": "a/old:1.0.0", "count": 7 },
        });
        let page = page_of(&serde_json::to_vec(&body).unwrap()).unwrap();
        let names: Vec<_> = page
            .entries
            .iter()
            .map(|e| (e.registry_name.as_str(), e.deprecated))
            .collect();
        assert_eq!(names, [("a/kept", false), ("a/old", true)]);
        assert_eq!(
            page.entries[1].status_message.as_deref(),
            Some("Use the new one")
        );
        assert_eq!(page.skipped, 5);
        assert!(page.more);
    }

    #[test]
    fn a_query_is_three_characters_or_more_and_one_search_value() {
        assert!(matches!(request_url("  ab  "), Err(Error::Invalid(_))));
        let url = request_url("a&include_deleted=true").unwrap();
        let pairs: Vec<_> = url.query_pairs().collect();
        assert_eq!(pairs.len(), 3, "{url}");
        assert_eq!(pairs[0], ("search".into(), "a&include_deleted=true".into()));
    }

    #[test]
    fn a_rate_limit_says_to_wait() {
        assert_eq!(
            status_error(StatusCode::TOO_MANY_REQUESTS).to_string(),
            "The Official MCP Registry is limiting requests from this network. Try again in a minute."
        );
    }

    /// The shape `RegistrySearch` has in src/lib/types.ts.
    #[test]
    fn wire_format_matches_the_typescript_types() {
        let search = RegistrySearch {
            entries: vec![RegistryEntry {
                registry_name: "io.github.x/y".into(),
                title: None,
                description: "Does y".into(),
                version: "1.0.0".into(),
                deprecated: true,
                status_message: Some("Moved".into()),
                runner: Runner::Pypi,
                server: McpServer::Stdio {
                    command: "uvx".into(),
                    args: plain(&["y@1.0.0", ""]),
                    env: BTreeMap::from([("K".into(), McpValue::Plain(String::new()))]),
                },
                inputs: vec![
                    Input::Env {
                        name: "K".into(),
                        hint: "A key".into(),
                        secret: true,
                    },
                    Input::Header {
                        name: "H".into(),
                        hint: "h".into(),
                        secret: false,
                    },
                    Input::Arg {
                        index: 1,
                        hint: "a".into(),
                        secret: true,
                    },
                    Input::Url { hint: "u".into() },
                ],
                website_url: Some("https://y.example.com".into()),
            }],
            skipped: 2,
            more: false,
        };
        assert_eq!(
            serde_json::to_value(&search).unwrap(),
            json!({
                "entries": [{
                    "registryName": "io.github.x/y",
                    "title": null,
                    "description": "Does y",
                    "version": "1.0.0",
                    "deprecated": true,
                    "statusMessage": "Moved",
                    "runner": "pypi",
                    "server": { "transport": "stdio", "command": "uvx", "args": ["y@1.0.0", ""], "env": { "K": "" } },
                    "inputs": [
                        { "field": "env", "name": "K", "hint": "A key", "secret": true },
                        { "field": "header", "name": "H", "hint": "h", "secret": false },
                        { "field": "arg", "index": 1, "hint": "a", "secret": true },
                        { "field": "url", "hint": "u" },
                    ],
                    "websiteUrl": "https://y.example.com",
                }],
                "skipped": 2,
                "more": false,
            })
        );
    }
}
