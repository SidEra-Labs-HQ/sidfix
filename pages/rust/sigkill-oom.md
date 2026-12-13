+++
id = "rust-sigkill-oom"
title = "could not compile ... (signal: 9, SIGKILL: kill) - out of memory"
tools = ["cargo", "rustc"]
platforms = ["linux", "macos"]
match = [
  '(?s)could not compile `(?P<crate>[^`]+)`.*?\(signal: 9, SIGKILL: kill\)',
  'process didn.t exit successfully: .*\(signal: 9, SIGKILL: kill\)',
]
examples = [
  '''
error: could not compile `polars-core` (lib)

Caused by:
  process didn't exit successfully: `/home/sam/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc --crate-name polars_core --edition=2021 src/lib.rs --crate-type lib -C opt-level=3` (signal: 9, SIGKILL: kill)
warning: build failed, waiting for other jobs to finish...
''',
]
+++

## What happened

The operating system killed rustc while it was compiling `{crate}`. Almost always that's the out-of-memory killer: the machine, container or CI runner ran out of RAM. It's common with big crates, release builds with LTO, and small VMs or Docker containers with a memory limit.

## Fix

Confirm it was the OOM killer (Linux):

```sh
sudo dmesg | grep -i -E 'killed process|out of memory'
```

Build with fewer parallel jobs, so fewer rustc processes share the memory:

```sh
cargo build -j 2
# or for every build, including CI:
export CARGO_BUILD_JOBS=2
```

Cut debug info, which takes a lot of memory. In `Cargo.toml`:

```toml
[profile.dev]
debug = "line-tables-only"
```

If it only happens in release builds, try turning off fat LTO (`lto = false` or `lto = "thin"`) and raising `codegen-units` in `[profile.release]`.

Or give the build more memory: raise the Docker or CI memory limit, or add swap.

## Why

rustc can use several GB of RAM on a single large crate, and Cargo runs one rustc per CPU core by default. When the system runs out, the kernel picks the biggest process and sends it SIGKILL, so rustc dies without printing an error of its own.
