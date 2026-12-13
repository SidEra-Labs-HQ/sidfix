+++
id = "rust-file-lock"
title = "Cargo stuck on 'Blocking waiting for file lock'"
tools = ["cargo", "rust-analyzer"]
match = [
  'Blocking waiting for file lock on (?P<what>package cache|build directory|artifact directory|the registry index)',
]
examples = [
  '    Blocking waiting for file lock on package cache',
  '    Blocking waiting for file lock on build directory',
]
+++

## What happened

Cargo wants the lock on the {what}, but another Cargo process holds it. Most often that's your editor: rust-analyzer runs `cargo check` in the background whenever you open or save a file, and your terminal build waits for it.

## Fix

Usually you just wait a few seconds. If it never finishes, find what's running:

```sh
# macOS / Linux
ps aux | grep -E 'cargo|rustc'
```

```powershell
# Windows
Get-Process cargo, rustc -ErrorAction SilentlyContinue
```

If it's rust-analyzer, let it finish, or give it its own target directory so it stops locking yours. In VS Code `settings.json`:

```json
"rust-analyzer.cargo.targetDir": true
```

If a stale Cargo process is left over from a crashed build, stop it:

```sh
pkill cargo         # macOS / Linux
```

```powershell
Get-Process cargo | Stop-Process   # Windows
```

Only delete lock files by hand if you are sure no Cargo process is running.

## Why

Cargo takes a file lock on the shared package cache (`~/.cargo`) and on the `target` directory so two builds don't write the same files at once. Any second process waits until the first one is done.
