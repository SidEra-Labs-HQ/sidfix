+++
id = "go-toolchain-too-old"
title = "go.mod requires a newer Go (GOTOOLCHAIN=local)"
tools = ["go"]
match = [
  'go\.mod requires go >= (?P<required>\d+\.\d+[\w.]*) \(running go (?P<running>\d+\.\d+[\w.]*); GOTOOLCHAIN=(?P<toolchain>[\w.+-]+)\)',
  '''invalid go version '(?P<required>\d+\.\d+\.\d+)': must match format 1\.23''',
]
examples = [
  'go: go.mod requires go >= 1.23.0 (running go 1.22.2; GOTOOLCHAIN=local)',
  '''
go: errors parsing go.mod:
/home/sam/hello/go.mod:3: invalid go version '1.22.0': must match format 1.23
''',
]
+++

## What happened

The `go` line in `go.mod` says this module needs Go {required}, but your installed Go is older. Go can download the right toolchain by itself, but it's turned off here (`GOTOOLCHAIN=local`). Some Linux distro packages and Docker images set that by default.

The second form of the error comes from Go 1.20 or older, which doesn't understand three-part versions like `1.22.0` at all.

## Fix

Install a newer Go:

```sh
# macOS
brew upgrade go
```

```powershell
# Windows
winget upgrade --id GoLang.Go
```

On Linux, download the current release from https://go.dev/dl/ instead of relying on the distro package if it's behind. In Docker, bump the image tag, for example `golang:1.23`.

Or, if you have Go 1.21 or newer, let it fetch the toolchain the module asks for:

```sh
go env -w GOTOOLCHAIN=auto
go version
```

If you own the module and don't actually need the newer Go, you can lower the requirement instead. Only do this if the code builds on the older version:

```sh
go mod edit -go=1.22
```

## Why

Since Go 1.21 the `go` line in `go.mod` is a hard minimum, not a hint. With `GOTOOLCHAIN=auto` Go switches to a newer toolchain when needed; with `local` it refuses and stops.
