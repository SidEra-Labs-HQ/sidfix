//! Optional: ask a model when no community entry matches.
//!
//! Off unless the user passes `--ai`. Talks to any OpenAI-compatible endpoint:
//! Ollama (the default, fully local), LM Studio, SidWeave, or a hosted API.

use std::env;
use std::time::Duration;

use serde_json::{json, Value};

const SYSTEM: &str = "You explain software error messages to developers. Reply in Markdown with exactly \
three sections: `## What happened` (one short paragraph), `## Fix` (the most likely fix first, with \
commands in fenced code blocks, macOS/Linux and Windows variants when they differ), and `## Why` (one or \
two sentences). Be brief and concrete. Never suggest disabling security checks as the main fix. If you \
are not sure, say so.";

pub struct Config {
    pub url: String,
    pub model: String,
    pub key: Option<String>,
}

impl Config {
    pub fn from_env() -> Config {
        Config {
            url: env::var("SIDFIX_AI_URL").unwrap_or_else(|_| "http://localhost:11434/v1".into()),
            model: env::var("SIDFIX_AI_MODEL").unwrap_or_else(|_| "llama3.2".into()),
            key: env::var("SIDFIX_AI_KEY").ok().filter(|k| !k.is_empty()),
        }
    }
}

pub fn explain(cfg: &Config, error_text: &str) -> Result<String, String> {
    // Keep the prompt small: the tail of the output is where errors usually are.
    let tail: String = {
        let lines: Vec<&str> = error_text.lines().collect();
        lines[lines.len().saturating_sub(60)..].join("\n")
    };
    let body = json!({
        "model": cfg.model,
        "temperature": 0.2,
        "messages": [
            {"role": "system", "content": SYSTEM},
            {"role": "user", "content": format!("Explain this error and how to fix it:\n\n```\n{tail}\n```")},
        ],
    });
    let url = format!("{}/chat/completions", cfg.url.trim_end_matches('/'));
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(120)).build();
    let mut req = agent.post(&url);
    if let Some(key) = &cfg.key {
        req = req.set("Authorization", &format!("Bearer {key}"));
    }
    let resp: Value = req
        .send_json(body)
        .map_err(|e| format!("could not reach {url}: {e}"))?
        .into_json()
        .map_err(|e| format!("unexpected reply from {url}: {e}"))?;
    resp["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .ok_or_else(|| format!("no answer in reply from {url}"))
}
