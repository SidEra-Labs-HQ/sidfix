+++
id = "rust-openssl-sys"
title = "openssl-sys build fails: Could not find directory of OpenSSL installation"
tools = ["cargo"]
match = [
  'Could not find directory of OpenSSL installation',
  'failed to run custom build command for `openssl-sys v(?P<version>[^`]+)`',
]
examples = [
  '''
error: failed to run custom build command for `openssl-sys v0.9.103`

Caused by:
  process didn't exit successfully: `/home/sam/app/target/debug/build/openssl-sys-2b4f5c0f1e8d7a6c/build-script-main` (exit status: 101)
  --- stderr
  thread 'main' panicked at /home/sam/.cargo/registry/src/index.crates.io-6f17d22bba15001f/openssl-sys-0.9.103/build/find_normal.rs:190:5:


  Could not find directory of OpenSSL installation, and this `-sys` crate cannot
  proceed without this knowledge. If OpenSSL is installed and this crate had
  trouble finding it,  you can set the `OPENSSL_DIR` environment variable for the
  compilation process.

  Make sure you also have the development packages of openssl installed.
  For example, `libssl-dev` on Ubuntu or `openssl-devel` on Fedora.
''',
]
+++

## What happened

Some crate in your dependency tree (often `reqwest`, `native-tls` or `git2`) needs OpenSSL. The `openssl-sys` build script looked for the OpenSSL headers and libraries on your machine and didn't find them.

## Fix

Install the OpenSSL development package and `pkg-config`:

```sh
# Debian / Ubuntu
sudo apt install pkg-config libssl-dev

# Fedora / RHEL
sudo dnf install pkgconf-pkg-config openssl-devel

# Alpine
apk add pkgconf openssl-dev

# macOS
brew install openssl@3
export OPENSSL_DIR="$(brew --prefix openssl@3)"
```

Then run `cargo build` again.

On Windows the simplest route is to avoid system OpenSSL. If the dependency is `reqwest`, switch it to rustls:

```toml
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
```

Or build OpenSSL from source as part of your build (needs Perl on Windows, for example Strawberry Perl):

```toml
openssl = { version = "0.10", features = ["vendored"] }
```

Run `cargo tree -i openssl-sys` to see which of your dependencies pulls it in.

## Why

`openssl-sys` is a thin binding to the C library. It doesn't contain OpenSSL itself, so the build script has to find an installed copy, usually via `pkg-config` or `OPENSSL_DIR`. Runtime packages like `openssl` or `libssl3` aren't enough; you need the `-dev`/`-devel` package with the headers.
