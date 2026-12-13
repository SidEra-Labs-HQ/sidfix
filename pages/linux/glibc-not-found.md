+++
id = "linux-glibc-not-found"
title = "GLIBC_2.XX not found (binary built for a newer glibc)"
tools = ["ld.so", "bash", "docker"]
platforms = ["linux"]
match = [
  'version `GLIBC_(?P<version>[\d.]+)\x27 not found \(required by (?P<command>[^)]+)\)',
]
examples = [
  '''./myapp: /lib/x86_64-linux-gnu/libc.so.6: version `GLIBC_2.34' not found (required by ./myapp)''',
  '''node: /lib64/libc.so.6: version `GLIBC_2.28' not found (required by node)''',
]
+++

## What happened

`{command}` was built on a system with a newer glibc than the one you're running. It needs `GLIBC_{version}` or later, and your distro ships an older version. Typical case: building on a new Ubuntu and running on an older server, or downloading a prebuilt release that targets newer distros.

## Fix

Check which glibc you have:

```sh
ldd --version
```

Then pick one:

- Download a build made for older systems. Many projects publish a `musl` or "static" build that doesn't depend on glibc at all.
- Build it yourself on the target machine, or on the oldest distro you need to support. glibc is backward compatible, not forward compatible, so build on old and run on new.
- Run it in a container with a newer base image, for example `FROM debian:bookworm` or `FROM ubuntu:24.04`.
- Upgrade the OS. Old releases (CentOS 7, Ubuntu 18.04 and similar) are past end of life and newer tools are dropping them.

For Rust, `cargo zigbuild --target x86_64-unknown-linux-gnu.2.17` or a `musl` target lets you build binaries for old glibc. For Go, `CGO_ENABLED=0` gives a static binary.

Don't replace or symlink the system `libc.so.6` by hand. Almost every program on the machine depends on it, and a wrong one can leave the system unable to boot.

## Why

Programs record the minimum glibc symbol versions they were linked against. At startup the dynamic loader checks that the system's glibc provides those versions and refuses to run the program if it doesn't.
