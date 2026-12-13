//! `sidfix lint`: the quality gate every entry has to pass.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::entry::Database;
use crate::matcher::{clean, find, score_entry};

const REQUIRED_SECTIONS: [&str; 3] = ["What happened", "Fix", "Why"];

pub struct Report {
    pub problems: Vec<String>,
    pub entries: usize,
    pub examples: usize,
}

pub fn check(db: &Database) -> Report {
    static ID: OnceLock<Regex> = OnceLock::new();
    let id_re = ID.get_or_init(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)+$").unwrap());
    static PLACEHOLDER: OnceLock<Regex> = OnceLock::new();
    let ph_re = PLACEHOLDER.get_or_init(|| Regex::new(r"\{([a-z_][a-z0-9_]*)\}").unwrap());

    let mut problems: Vec<String> = db.errors.iter().map(|e| format!("{}: {}", e.source, e.message)).collect();
    let mut seen: HashMap<&str, &str> = HashMap::new();
    let mut examples = 0;

    for e in &db.entries {
        let f = &e.front;
        let at = &e.source;
        let mut bad = |msg: String| problems.push(format!("{at} ({}): {msg}", f.id));

        if !id_re.is_match(&f.id) {
            bad("id must be lowercase words joined by `-`, like `node-eaddrinuse`".into());
        }
        let folder = e.source.split('/').next().unwrap_or("");
        if !f.id.starts_with(&format!("{folder}-")) {
            bad(format!("id must start with its folder name `{folder}-`"));
        }
        if let Some(other) = seen.insert(&f.id, &e.source) {
            bad(format!("id already used by {other}"));
        }
        if f.title.trim().is_empty() {
            bad("title is empty".into());
        }
        if f.patterns.is_empty() {
            bad("needs at least one `match` pattern".into());
        }
        if f.examples.is_empty() {
            bad("needs at least one example of the real error".into());
        }
        for p in &f.patterns {
            if p.trim().len() < 8 {
                bad(format!("match pattern {p:?} is too short to be specific"));
            }
        }
        let sections: Vec<String> = e.sections().into_iter().map(|(h, _)| h).collect();
        for want in REQUIRED_SECTIONS {
            if !sections.iter().any(|h| h == want) {
                bad(format!("missing `## {want}` section"));
            }
        }
        let groups = e.group_names();
        for cap in ph_re.captures_iter(&e.body) {
            let name = &cap[1];
            if !groups.contains(name) && !looks_like_code_brace(&e.body, cap.get(0).unwrap().start()) {
                bad(format!("placeholder {{{name}}} has no matching named group in `match`"));
            }
        }
        for id in &f.see_also {
            if db.get(id).is_none() {
                bad(format!("see_also points to unknown id `{id}`"));
            }
        }

        for (i, ex) in f.examples.iter().enumerate() {
            examples += 1;
            let text = clean(ex);
            let Some(own) = score_entry(e, &text) else {
                bad(format!("example {} is not matched by any of its own patterns", i + 1));
                continue;
            };
            if let Some(top) = find(db, &text).into_iter().next() {
                if top.entry.front.id != f.id && top.score >= own.score {
                    bad(format!(
                        "example {} is claimed by `{}` (score {} vs {}); make the patterns more specific",
                        i + 1,
                        top.entry.front.id,
                        top.score,
                        own.score
                    ));
                }
            }
        }
    }
    Report { problems, entries: db.entries.len(), examples }
}

/// `${name}` in shell snippets is code, not a placeholder.
fn looks_like_code_brace(body: &str, at: usize) -> bool {
    at > 0 && body.as_bytes()[at - 1] == b'$'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_database_is_clean() {
        let db = Database::embedded();
        let r = check(&db);
        assert!(r.problems.is_empty(), "lint problems:\n{}", r.problems.join("\n"));
        assert!(r.entries > 0);
    }
}
