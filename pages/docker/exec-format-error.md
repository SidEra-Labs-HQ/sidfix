+++
id = "docker-exec-format-error"
title = "exec format error (wrong CPU architecture)"
tools = ["docker", "docker-compose", "kubectl"]
match = [
  'exec (?P<command>\S+): exec format error',
  'exec user process caused:? "?exec format error',
  'The requested image\x27s platform \((?P<image_platform>[^)]+)\) does not match the detected host platform \((?P<host_platform>[^)]+)\)',
]
examples = [
  'exec /usr/local/bin/docker-entrypoint.sh: exec format error',
  'standard_init_linux.go:228: exec user process caused: exec format error',
  '''WARNING: The requested image's platform (linux/amd64) does not match the detected host platform (linux/arm64/v8) and no specific platform was requested''',
]
+++

## What happened

The container tried to run a program built for a different CPU. The classic case: an image built on an Apple Silicon Mac (arm64) deployed to an x86 server (amd64), or the other way round. It can also happen when an entrypoint script has no shebang line.

## Fix

Check which architecture the image has and which one the host is:

```sh
docker image inspect <image> --format '{{.Os}}/{{.Architecture}}'
uname -m        # x86_64 = amd64, aarch64/arm64 = arm64
```

Rebuild for the platform you deploy to:

```sh
docker build --platform linux/amd64 -t myapp .
```

Or build one multi-arch image that works on both:

```sh
docker buildx build --platform linux/amd64,linux/arm64 -t myrepo/myapp:latest --push .
```

In Compose you can pin it per service with `platform: linux/amd64`.

If the architectures match, look at the entrypoint script. It must start with a shebang like `#!/bin/sh` on the very first line, and must not have Windows line endings.

## Why

A binary is machine code for one CPU family. The kernel can't load an amd64 binary on arm64 (or vice versa) unless emulation is set up, so `exec` fails with `ENOEXEC`, which prints as "exec format error".
