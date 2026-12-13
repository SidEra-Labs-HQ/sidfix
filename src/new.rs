//! `sidfix new`: write a starter entry from a real error.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// The line most likely to be the actual error message.
fn error_line(text: &str) -> &str {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let keywords = ["error", "fatal", "denied", "failed", "not found", "exception", "cannot", "can't"];
    lines
        .iter()
        .find(|l| {
            let low = l.to_lowercase();
            keywords.iter().any(|k| low.contains(k))
        })
        .or(lines.first())
        .copied()
        .unwrap_or("")
}

/// Turn an error line into a starting regex: escaped, with numbers generalised.
pub fn suggest_pattern(line: &str) -> String {
    let short: String = line.chars().take(120).collect();
    let escaped = regex::escape(short.trim());
    let digits = Regex::new(r"\d+").unwrap();
    digits.replace_all(&escaped, r"\d+").into_owned()
}

fn slug(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() > 1 && !w.chars().all(|c| c.is_ascii_digit()))
        .take(4)
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() { "new-error".into() } else { words.join("-") }
}

pub fn write_entry(pages: &Path, area: &str, text: &str, ai_draft: Option<&str>) -> Result<PathBuf, String> {
    let area = area.to_lowercase();
    let line = error_line(text);
    let name = slug(line);
    let id = format!("{area}-{name}");
    let dir = pages.join(&area);
    let path = dir.join(format!("{name}.md"));
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    let example: String = text.lines().rev().take(15).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
    let body = ai_draft.map(str::to_string).unwrap_or_else(|| {
        "## What happened\n\nTODO: one short paragraph in plain words.\n\n## Fix\n\nTODO: the commands that fix it, most likely cause first.\n\n```sh\n\n```\n\n## Why\n\nTODO: one or two sentences.".into()
    });
    let doc = format!(
        "+++\nid = \"{id}\"\ntitle = \"TODO: what a person would call this problem\"\ntools = [\"{area}\"]\nmatch = [\n  '{}',\n]\nexamples = [\n  '''\n{}\n''',\n]\n+++\n\n{}\n",
        suggest_pattern(line).replace('\'', "."),
        example.replace("'''", "' ' '"),
        body
    );
    fs::create_dir_all(&dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    fs::write(&path, doc).map_err(|e| format!("can't write {}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_error_line_and_generalises_numbers() {
        let text = "> app@1.0.0 dev\n> vite\n\nError: listen EADDRINUSE: address already in use :::5173\n";
        assert_eq!(error_line(text), "Error: listen EADDRINUSE: address already in use :::5173");
        let p = suggest_pattern(error_line(text));
        assert!(Regex::new(&p).unwrap().is_match("Error: listen EADDRINUSE: address already in use :::3000"));
    }

    #[test]
    fn scaffold_parses_as_entry() {
        let dir = std::env::temp_dir().join(format!("sidfix-test-{}", std::process::id()));
        let path = write_entry(&dir, "misc", "fatal: something broke 42 times", None).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let e = crate::entry::Entry::parse("misc/x.md", &text).unwrap();
        assert!(e.regexes[0].is_match("fatal: something broke 7 times"));
        let _ = fs::remove_dir_all(dir);
    }
}
