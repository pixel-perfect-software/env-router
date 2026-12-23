//! The top-level text values of a markdown file's frontmatter, for an item's name and
//! description. Only the parser's events are pulled (`Parser::next_token`), never
//! `YamlLoader` or `Parser::load`: `load` recurses once per level of nesting, so a small file of
//! `- - - -` could overflow the stack and take the app down, and the loader copies every alias,
//! so it can be made to use huge memory.

use std::collections::BTreeMap;

use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::TScalarStyle;

/// How many characters of a name or a description are kept.
const MAX_LINE: usize = 200;

/// The frontmatter doesn't close, or isn't YAML EnvRouter can read. The parser's own message is
/// dropped: it can quote the file.
#[derive(Debug, PartialEq, Eq)]
pub struct Unparsed;

/// The top-level text values of `text`'s frontmatter; none when it has no frontmatter. Lists,
/// maps, aliases and empty values count as absent. `text` may be only the start of its file: a
/// block that doesn't close within it is [`Unparsed`].
pub fn fields(text: &str) -> Result<BTreeMap<String, String>, Unparsed> {
    let text = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut lines = text.split('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok(BTreeMap::new());
    }
    let mut block = Vec::new();
    loop {
        let line = lines.next().ok_or(Unparsed)?;
        if line.trim_end() == "---" {
            break;
        }
        block.push(line);
    }
    parse(&block.join("\n")).or_else(|_| {
        let repaired: Vec<String> = block.iter().map(|line| quoted(line)).collect();
        parse(&repaired.join("\n"))
    })
}

/// `text` as one line that's safe to print: whitespace collapsed, control characters dropped
/// (a terminal would obey them), and cut at [`MAX_LINE`] characters.
pub fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut line = words.join(" ");
    line.retain(|c| !c.is_control());
    if let Some((end, _)) = line.char_indices().nth(MAX_LINE) {
        line.truncate(end);
        line.push('…');
    }
    line
}

/// A top-level `key: value` whose plain value agents' own readers take as text, though YAML
/// doesn't (it holds `: `, or starts like a list, a map or an alias), single-quoted.
fn quoted(line: &str) -> String {
    let unchanged = || line.to_string();
    if line.starts_with(char::is_whitespace) || line.starts_with(['#', '-']) {
        return unchanged();
    }
    let Some((key, value)) = line.split_once(": ") else {
        return unchanged();
    };
    let value = value.split(" #").next().unwrap_or_default().trim();
    let needs = value.contains(": ") || value.starts_with(['[', '{', '@', '*', '`']);
    if !needs || value.starts_with(['"', '\'', '|', '>']) {
        return unchanged();
    }
    format!("{key}: '{}'", value.replace('\'', "''"))
}

/// Walks the events, keeping depth in a counter: the pairs of the top mapping whose key and
/// value are both text.
fn parse(block: &str) -> Result<BTreeMap<String, String>, Unparsed> {
    let mut parser = Parser::new_from_str(block);
    let mut found = BTreeMap::new();
    let mut depth = 0_usize;
    let mut top_is_map = false;
    // The key waiting for its value; `Some(None)` for a key that isn't text.
    let mut key: Option<Option<String>> = None;
    loop {
        let (event, _) = parser.next_token().map_err(|_| Unparsed)?;
        let node = match event {
            Event::StreamEnd | Event::DocumentEnd => return Ok(found),
            Event::Scalar(text, style, ..) => {
                let null = style == TScalarStyle::Plain
                    && matches!(text.as_str(), "" | "~" | "null" | "Null" | "NULL");
                Some((!null).then_some(text))
            }
            Event::Alias(_) => Some(None),
            Event::MappingStart(..) | Event::SequenceStart(..) => {
                if depth == 0 {
                    top_is_map = matches!(event, Event::MappingStart(..));
                }
                depth += 1;
                // A collection in the top mapping is a whole key or value.
                if depth == 2 && top_is_map && key.take().is_none() {
                    key = Some(None);
                }
                None
            }
            Event::MappingEnd | Event::SequenceEnd => {
                depth = depth.saturating_sub(1);
                None
            }
            Event::Nothing | Event::StreamStart | Event::DocumentStart => None,
        };
        if let Some(node) = node {
            if depth == 1 && top_is_map {
                match key.take() {
                    None => key = Some(node),
                    Some(name) => {
                        if let (Some(name), Some(value)) = (name, node) {
                            found.insert(name, value);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, key: &str) -> Option<String> {
        fields(text).unwrap().get(key).map(|value| one_line(value))
    }

    #[test]
    fn folded_quoted_and_commented_values_give_one_clean_line() {
        let text = "\u{feff}---\r\nname: \"deploy\" # the name\r\ntools:\r\n  - a: b\r\nnone: ~\r\ndescription: >\r\n  Ship the\r\n  branch\u{1b}.\r\n---\r\nbody: no\r\n";
        assert_eq!(line(text, "name").as_deref(), Some("deploy"));
        assert_eq!(
            line(text, "description").as_deref(),
            Some("Ship the branch.")
        );
        assert_eq!(
            fields(text).unwrap().keys().collect::<Vec<_>>(),
            ["description", "name"]
        );
    }

    #[test]
    fn an_unquoted_colon_is_repaired_and_a_hopeless_block_is_unparsed() {
        let text = "---\ndescription: Use when: it's late\n---\n";
        assert_eq!(
            line(text, "description").as_deref(),
            Some("Use when: it's late")
        );
        assert_eq!(fields("---\n\"open\n---\n"), Err(Unparsed));
        assert_eq!(fields("---\nname: never closed\n"), Err(Unparsed));
    }

    #[test]
    fn deep_nesting_does_not_overflow_the_stack() {
        let text = format!("---\nname: a\nx:\n {}y\n---\n", "- ".repeat(30_000));
        // Read or refused, on a thread with a small stack, without taking the process down.
        let read = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || fields(&text).map(|found| found.len()))
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(read, Ok(1));
    }
}
