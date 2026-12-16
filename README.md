<p align="center">
  <img src="assets/logo-with-wordmark.svg" alt="SidFix" width="300">
</p>

<p align="center">
  <strong>Paste an error. Get the fix.</strong><br>
  Plain-English explanations for the errors you actually hit, written by people who hit them first. Works offline.
</p>

<p align="center">
  <a href="https://github.com/SidEra-Labs-HQ/sidfix/actions/workflows/ci.yml"><img src="https://github.com/SidEra-Labs-HQ/sidfix/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT license"></a>
</p>

---

```console
$ npm run dev
Error: listen EADDRINUSE: address already in use :::3000

$ npm run dev 2>&1 | sidfix

  Port already in use (EADDRINUSE)  node-eaddrinuse

  What happened
  Something else is already listening on port 3000, so your server can't start
  there. Usually it's an old copy of the same dev server that didn't shut down.

  Fix
  Find out what is holding the port:

      # macOS / Linux
      lsof -i :3000
  ...
```

You've seen most errors before, and so has everyone else. The fix used to live in a Stack Overflow answer from 2014 or a GitHub issue with 300 thumbs-up. SidFix keeps those fixes in one place, as short pages anyone can improve, and ships them inside a single small binary. No account, no API key, no network needed.

## Install

```sh
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/SidEra-Labs-HQ/sidfix/main/scripts/install.sh | sh
```

```powershell
# Windows
irm https://raw.githubusercontent.com/SidEra-Labs-HQ/sidfix/main/scripts/install.ps1 | iex
```

Or with Rust: `cargo install --git https://github.com/SidEra-Labs-HQ/sidfix`.

## Use it

```sh
# Pipe any failing command into it
cargo build 2>&1 | sidfix

# Or let SidFix run the command and explain only if it fails
sidfix run -- npm install

# Or just paste the message
sidfix "Permission denied (publickey)"

# Browse
sidfix search docker
sidfix show git-detached-head
sidfix list
```

`--json` prints machine-readable output, so editors, scripts and AI coding agents can look up a known, human-checked fix before guessing one.

## What's in it

78 entries so far, each with real error output that the build checks against it:

| Area | Examples |
|---|---|
| Node, npm, TypeScript | `EADDRINUSE`, `ERESOLVE`, `ERR_REQUIRE_ESM`, heap out of memory, `TS2307` |
| Python | `externally-managed-environment`, `CERTIFICATE_VERIFY_FAILED`, Visual C++ 14.0 required, NumPy 2 ABI |
| git, GitHub, SSH | push rejected, divergent branches, dubious ownership, `Permission denied (publickey)`, host key changed |
| Docker, Linux, Windows | daemon not running, `exec format error`, dpkg lock, `GLIBC_2.xx not found`, execution policy |
| Rust, Go, Java | `link.exe` not found, `openssl-sys`, missing `go.sum` entry, `UnsupportedClassVersionError` |

Every fix tries the most likely cause first, gives Windows commands where they differ, and never tells you to switch off a safety check to make an error go away.

## When there's no entry yet

```sh
sidfix --ai "some error nobody has written up"
```

With `--ai`, SidFix asks a model only when no entry matches, and labels the answer as an unreviewed AI guess. By default it talks to [Ollama](https://ollama.com) on your own machine. Point it anywhere OpenAI-compatible:

| Variable | Default |
|---|---|
| `SIDFIX_AI_URL` | `http://localhost:11434/v1` |
| `SIDFIX_AI_MODEL` | `llama3.2` |
| `SIDFIX_AI_KEY` | (none) |

AI is never needed for the core. If its answer worked, turn it into an entry so the next person doesn't need a model at all:

```sh
your-command 2>&1 | sidfix new --area node
```

## Add a fix

If an error cost you an hour, it's worth five minutes to save the next person that hour. Entries are plain Markdown with a few lines of TOML at the top. See [CONTRIBUTING.md](CONTRIBUTING.md). `sidfix lint` checks your entry before you open a pull request: every example has to be matched by its own entry, and no other entry may claim it.

## How it works

Each entry lists regular expressions that recognise the error, plus real examples of it. SidFix strips colour codes from your output, scores every entry (patterns matched first, then how much of the text they cover, so specific beats vague), and shows the best one. Named groups in a pattern, like the port number, are filled into the fix you see.

## Limitations

SidFix is an early prototype (v0.1). Be aware that:

- 78 entries is a start, not coverage. Most errors you hit won't have an entry yet.
- Some example error text was written from memory, not pasted from a real run. If an entry's wording doesn't match what your tool prints, please open an issue or a PR.
- Matching uses regular expressions. If a tool rewords its error in a new version, the entry stops matching until someone adds the new wording.
- Entries are English only.
- `--ai` answers are unreviewed guesses from whatever model you point it at.

## Part of SidEra Labs

SidFix is built by [SidEra Labs](https://sidera-labs-hq.github.io/), an independent lab making open-source tools that are useful with or without AI, alongside [SidCheck](https://github.com/SidEra-Labs-HQ/sidcheck) and [SidGuard](https://github.com/SidEra-Labs-HQ/sidguard). More on the [SidFix page](https://sidera-labs-hq.github.io/projects/sidfix/). MIT licensed.
