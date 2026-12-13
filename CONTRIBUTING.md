# Contributing to SidFix

SidFix is only as good as its entries. Every entry is one Markdown file in `pages/<area>/`, written and reviewed by people who have actually hit the error.

## The short version

1. Copy the error text you got.
2. Run `sidfix new` and paste it. It writes a starter file with your error as the first example.
3. Fill in the three sections, tighten the `match` patterns, and run `sidfix lint`.
4. Open a pull request.

## Entry format

An entry is TOML front matter between `+++` lines, followed by Markdown:

```markdown
+++
id = "node-eaddrinuse"
title = "Port already in use (EADDRINUSE)"
tools = ["node", "npm"]
match = [
  'EADDRINUSE: address already in use (?:[\d.]*|::|\[::\]):?:?(?P<port>\d+)',
]
examples = [
  'Error: listen EADDRINUSE: address already in use :::3000',
]
+++

## What happened
...

## Fix
...

## Why
...
```

| Field | Required | Notes |
|---|---|---|
| `id` | yes | Lowercase, `area-short-name`. Unique across all pages. Must match the file's area folder prefix. |
| `title` | yes | What a person would call the problem, plus the error code if there is one. |
| `tools` | yes | Lowercase names of the tools that print this error. Used by `sidfix search`. |
| `match` | yes | One or more [Rust regex](https://docs.rs/regex/latest/regex/#syntax) patterns. Use single-quoted TOML strings so backslashes need no escaping. |
| `examples` | yes | Real error output, pasted as you saw it (trim long stack traces). At least one. `sidfix lint` checks that every example is matched by this entry **and** that no other entry ranks higher for it. |
| `platforms` | no | `linux`, `macos`, `windows` if the error only happens on some. |
| `see_also` | no | Ids of related entries. |

### Placeholders

A named group in a `match` pattern, like `(?P<port>\d+)`, can be used in the body as `{port}`. SidFix fills it in from the user's error. If the group didn't match, the placeholder shows as `<port>`.

### Writing the sections

- **What happened**: plain words, one short paragraph. Say what the user was most likely doing when it happened.
- **Fix**: the commands that fix it, most likely cause first. Give macOS/Linux and Windows versions when they differ. Never suggest disabling security (`--no-verify`, `chmod 777`, turning off TLS checks) as the main fix. If it's the only workaround, say clearly what it costs.
- **Why**: one or two sentences on the cause, for people who want to understand it.

Write like you're helping a friend at the next desk. Short sentences, no filler, no "Great question!".

### Good `match` patterns

- Anchor on the stable part of the message: the error code and fixed wording, not paths, versions or timestamps.
- Don't match something so generic that it catches unrelated errors (`error:` alone is useless).
- If the wording changed between versions, add one pattern per wording and an example of each.

## AI-drafted entries

`sidfix new --ai` can draft an entry with a local model. That's fine as a start, but you must check every command yourself before opening a PR. Say in the PR that it was AI-drafted. Untested fixes don't get merged.

## Code changes

```sh
cargo test
cargo run -- lint
```

Both must pass. Keep the binary small and dependency-light.
