+++
id = "linux-command-not-found"
title = "command not found"
tools = ["bash", "sh", "zsh", "dash"]
platforms = ["linux", "macos"]
match = [
  ': (?P<command>[^\s:$\x27]+): command not found',
  'zsh: command not found: (?P<command>\S+)',
  'sh: \d+: (?P<command>[^\s:]+): not found',
]
examples = [
  'bash: kubectl: command not found',
  './build.sh: line 12: yarn: command not found',
  'zsh: command not found: brew',
  '/bin/sh: 1: python: not found',
]
see_also = ["linux-crlf-bad-interpreter", "windows-command-not-recognized"]
+++

## What happened

The shell looked for a program called `{command}` in every folder on your `PATH` and didn't find it. Either it isn't installed, it's installed somewhere that isn't on `PATH`, or the name is different on this system (`python` vs `python3`, `docker-compose` vs `docker compose`).

## Fix

Check whether it exists anywhere:

```sh
command -v {command}
ls ~/.local/bin ~/go/bin ~/.cargo/bin 2>/dev/null
```

If it isn't installed, install it with your package manager. On Debian and Ubuntu, `command-not-found` often tells you the package name; otherwise search for it:

```sh
apt search {command}        # Debian / Ubuntu
dnf provides '*/{command}'   # Fedora / RHEL
brew install {command}      # macOS
```

If it's installed but not on `PATH` (common after `pip install --user`, `npm i -g`, `cargo install` or `go install`), add its folder to `PATH` in `~/.bashrc` or `~/.zshrc`, then open a new terminal:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

If you just installed it in this same terminal, run `hash -r` (bash) or `rehash` (zsh), or open a new terminal.

Inside a Docker image, slim and Alpine bases leave out a lot. Install the tool in the Dockerfile, for example `RUN apt-get update && apt-get install -y --no-install-recommends curl`.

## Why

The shell only runs programs it can find through `PATH`, unless you give a path like `./tool`. `/bin/sh: 1: X: not found` is the same error from `dash`, the `/bin/sh` on Debian and Ubuntu, which is what Dockerfile `RUN` lines and Makefiles use.
