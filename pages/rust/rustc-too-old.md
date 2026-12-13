+++
id = "rust-rustc-too-old"
title = "Dependency requires a newer rustc (rust-version)"
tools = ["cargo", "rustup"]
match = [
  'rustc (?P<current>\d+\.\d+\S*) is not supported by the following packages?:\s+(?P<crate>[\w-]+)@(?P<version>\S+) requires rustc (?P<required>\d+\.\d+\S*)',
  'package `(?P<crate>[\w-]+) v(?P<version>[^`]+)` cannot be built because it requires rustc (?P<required>\d+\.\d+\S*) or newer, while the currently active rustc version is (?P<current>\d+\.\d+\S*)',
]
examples = [
  '''
error: rustc 1.70.0 is not supported by the following packages:
  clap@4.5.4 requires rustc 1.74
  clap_builder@4.5.2 requires rustc 1.74
Either upgrade rustc or select compatible dependency versions with
`cargo update <name>@<current-ver> --precise <compatible-ver>`
where `<compatible-ver>` is the latest version supporting rustc 1.70.0
''',
  '''
error: package `clap_builder v4.5.2` cannot be built because it requires rustc 1.74 or newer, while the currently active rustc version is 1.70.0
Either upgrade to rustc 1.74 or newer, or use
cargo update -p clap_builder@4.5.2 --precise ver
where `ver` is the latest version of `clap_builder` supporting rustc 1.70.0
''',
]
+++

## What happened

`{crate}` {version} declares `rust-version = "{required}"` in its `Cargo.toml`, and you're building with rustc {current}. This usually shows up after `cargo update`, or on a fresh clone without a `Cargo.lock`, when Cargo picked the newest version of a dependency.

## Fix

Update Rust. This is almost always the right fix:

```sh
rustup update stable
rustc --version
```

If `rustc --version` still shows {current}, something is pinning the old toolchain. Check for a `rust-toolchain.toml` or `rust-toolchain` file in the project, or an override:

```sh
rustup show
rustup override list
```

If Rust came from your distro's package manager instead of rustup, it may lag behind. Install rustup from https://rustup.rs and use that.

If you must stay on {current} (for example, your project has an MSRV), pin the dependency to an older release that still supports it:

```sh
cargo update {crate}@{version} --precise <older-version>
```

## Why

Crates can set `rust-version` to say which compiler they need. Cargo checks it before building and stops early instead of failing with confusing compile errors.
