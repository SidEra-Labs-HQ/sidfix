//! Printing an entry nicely in a terminal, or as JSON for tools and agents.

use anstream::println;
use anstyle::{AnsiColor, Style};
use serde_json::json;

use crate::matcher::{fill, Match};

const TITLE: Style = AnsiColor::Green.on_default().bold();
const HEAD: Style = AnsiColor::Blue.on_default().bold();
const CODE: Style = AnsiColor::Cyan.on_default();
const DIM: Style = Style::new().dimmed();

pub fn print_match(m: &Match<'_>, others: &[&Match<'_>]) {
    let e = m.entry;
    println!();
    println!("  {TITLE}{}{TITLE:#}  {DIM}{}{DIM:#}", e.front.title, e.front.id);
    let body = fill(&e.body, e, &m.captures);
    print_markdown(&body);
    if !others.is_empty() {
        println!();
        println!("  {DIM}Also possible:{DIM:#}");
        for o in others {
            println!("    {}  {DIM}sidfix show {}{DIM:#}", o.entry.front.title, o.entry.front.id);
        }
    }
    println!();
}

/// A tiny Markdown renderer: headings, fenced code, `inline code`. Enough for entries.
pub fn print_markdown(text: &str) {
    let mut in_code = false;
    let mut blank = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            if !blank {
                println!();
            }
            blank = !in_code;
            continue;
        }
        if in_code {
            if line.trim_start().starts_with('#') {
                println!("      {DIM}{line}{DIM:#}");
            } else {
                println!("      {CODE}{line}{CODE:#}");
            }
            continue;
        }
        if let Some(h) = line.strip_prefix("## ") {
            if !blank {
                println!();
            }
            println!("  {HEAD}{h}{HEAD:#}");
            // Swallow the blank line that usually follows a heading.
            blank = true;
            continue;
        }
        if line.trim().is_empty() {
            if !blank {
                println!();
            }
            blank = true;
            continue;
        }
        blank = false;
        println!("  {}", inline(line));
    }
}

fn inline(line: &str) -> String {
    let mut out = String::new();
    for (i, part) in line.split('`').enumerate() {
        if i % 2 == 1 {
            out.push_str(&format!("{CODE}{part}{CODE:#}"));
        } else {
            out.push_str(&part.replace("**", ""));
        }
    }
    out
}

pub fn match_json(m: &Match<'_>) -> serde_json::Value {
    let e = m.entry;
    let sections: serde_json::Map<String, serde_json::Value> = e
        .sections()
        .into_iter()
        .map(|(h, t)| (h, json!(fill(&t, e, &m.captures))))
        .collect();
    json!({
        "id": e.front.id,
        "title": e.front.title,
        "tools": e.front.tools,
        "platforms": e.front.platforms,
        "captures": m.captures,
        "score": m.score,
        "sections": sections,
        "source": "community",
    })
}
