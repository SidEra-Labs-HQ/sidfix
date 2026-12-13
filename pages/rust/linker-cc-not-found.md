+++
id = "rust-linker-cc-not-found"
title = "linker `cc` not found (no C toolchain installed)"
tools = ["cargo", "rustc"]
platforms = ["linux", "macos"]
match = [
  'error: linker `(?P<linker>(?:[\w.+-]*-)?(?:cc|gcc|clang))` not found',
]
examples = [
  '''
   Compiling hello v0.1.0 (/home/sam/hello)
error: linker `cc` not found
  |
  = note: No such file or directory (os error 2)

error: could not compile `hello` (bin "hello") due to 1 previous error
''',
  '''
error: linker `aarch64-linux-gnu-gcc` not found
  |
  = note: No such file or directory (os error 2)
''',
]
see_also = ["rust-link-exe-not-found"]
+++

## What happened

Cargo compiled your code but couldn't find `{linker}` to link the final binary. This usually happens on a fresh Linux install, a slim Docker image, or a Mac without the Xcode command line tools.

## Fix

Install a C compiler and linker:

```sh
# Debian / Ubuntu
sudo apt update && sudo apt install build-essential

# Fedora / RHEL
sudo dnf install gcc

# Arch
sudo pacman -S base-devel

# Alpine
apk add build-base

# macOS
xcode-select --install
```

Then run `cargo build` again.

If `{linker}` has a target prefix like `aarch64-linux-gnu-gcc`, you are cross-compiling and need the cross linker for that target. On Debian/Ubuntu that's `sudo apt install gcc-aarch64-linux-gnu` (swap in your target). Or use [cross](https://github.com/cross-rs/cross), which builds inside a container that already has it.

## Why

rustc doesn't ship its own linker on Linux and macOS. It calls the system C compiler (`cc` by default) to link, so you need one installed even for pure Rust projects.
