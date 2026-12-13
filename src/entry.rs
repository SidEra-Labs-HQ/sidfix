//! Entries: one Markdown file per error, with TOML front matter.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use include_dir::{include_dir, Dir};
use regex::Regex;
use serde::Deserialize;

static EMBEDDED: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/pages");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Front {
    pub id: String,
    pub title: String,
    pub tools: Vec<String>,
    #[serde(rename = "match")]
    pub patterns: Vec<String>,
    pub examples: Vec<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub see_also: Vec<String>,
}

#[derive(Debug)]
pub struct Entry {
    pub front: Front,
    pub body: String,
    /// Where the entry came from, e.g. `node/eaddrinuse.md`.
    pub source: String,
    pub regexes: Vec<Regex>,
}

impl Entry {
    pub fn parse(source: &str, text: &str) -> Result<Entry, String> {
        let text = text.replace("\r\n", "\n");
        let rest = text
            .strip_prefix("+++\n")
            .ok_or("file must start with a `+++` line")?;
        let end = rest
            .find("\n+++\n")
            .or_else(|| rest.strip_suffix("\n+++").map(|r| r.len()))
            .ok_or("missing closing `+++` line")?;
        let front_src = &rest[..end];
        let body = rest[end..]
            .trim_start_matches('\n')
            .trim_start_matches("+++")
            .trim()
            .to_string();
        let front: Front = toml::from_str(front_src).map_err(|e| format!("front matter: {e}"))?;
        let mut regexes = Vec::new();
        for p in &front.patterns {
            regexes.push(Regex::new(p).map_err(|e| format!("bad match pattern {p:?}: {e}"))?);
        }
        Ok(Entry { front, body, source: source.to_string(), regexes })
    }

    /// Named capture groups across all patterns.
    pub fn group_names(&self) -> BTreeSet<String> {
        self.regexes
            .iter()
            .flat_map(|r| r.capture_names().flatten().map(str::to_string))
            .collect()
    }

    /// The body split into `## Heading` sections, in order.
    pub fn sections(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for line in self.body.lines() {
            if let Some(h) = line.strip_prefix("## ") {
                out.push((h.trim().to_string(), String::new()));
            } else if let Some((_, text)) = out.last_mut() {
                text.push_str(line);
                text.push('\n');
            }
        }
        for (_, text) in &mut out {
            *text = text.trim().to_string();
        }
        out
    }
}

pub struct LoadError {
    pub source: String,
    pub message: String,
}

/// All entries plus any files that failed to parse.
pub struct Database {
    pub entries: Vec<Entry>,
    pub errors: Vec<LoadError>,
}

impl Database {
    pub fn embedded() -> Database {
        let mut files = Vec::new();
        collect_embedded(&EMBEDDED, &mut files);
        Self::from_files(files)
    }

    pub fn from_dir(dir: &Path) -> std::io::Result<Database> {
        let mut paths = Vec::new();
        collect_fs(dir, &mut paths)?;
        let mut files = Vec::new();
        for p in paths {
            let rel = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            files.push((rel, fs::read_to_string(&p)?));
        }
        Ok(Self::from_files(files))
    }

    fn from_files(mut files: Vec<(String, String)>) -> Database {
        files.sort();
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        for (source, text) in files {
            match Entry::parse(&source, &text) {
                Ok(e) => entries.push(e),
                Err(message) => errors.push(LoadError { source, message }),
            }
        }
        Database { entries, errors }
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.front.id == id)
    }
}

fn collect_embedded(dir: &Dir<'_>, out: &mut Vec<(String, String)>) {
    for f in dir.files() {
        if f.path().extension().is_some_and(|x| x == "md") {
            if let Some(text) = f.contents_utf8() {
                out.push((f.path().to_string_lossy().replace('\\', "/"), text.to_string()));
            }
        }
    }
    for d in dir.dirs() {
        collect_embedded(d, out);
    }
}

fn collect_fs(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for item in fs::read_dir(dir)? {
        let path = item?.path();
        if path.is_dir() {
            collect_fs(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "md") {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "+++\nid = \"x-test\"\ntitle = \"T\"\ntools = [\"x\"]\nmatch = ['boom (?P<n>\\d+)']\nexamples = ['boom 1']\n+++\n\n## What happened\nA {n}\n\n## Fix\nB\n";

    #[test]
    fn parses_front_matter_and_sections() {
        let e = Entry::parse("x/test.md", SAMPLE).unwrap();
        assert_eq!(e.front.id, "x-test");
        assert_eq!(e.group_names().into_iter().collect::<Vec<_>>(), vec!["n"]);
        let s = e.sections();
        assert_eq!(s[0], ("What happened".into(), "A {n}".into()));
        assert_eq!(s[1].0, "Fix");
    }

    #[test]
    fn handles_crlf() {
        let e = Entry::parse("x/test.md", &SAMPLE.replace('\n', "\r\n")).unwrap();
        assert_eq!(e.front.title, "T");
    }

    #[test]
    fn rejects_unknown_fields() {
        let bad = SAMPLE.replace("title", "titel");
        assert!(Entry::parse("x/test.md", &bad).is_err());
    }
}
