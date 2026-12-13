+++
id = "go-mod-tidy-needed"
title = "missing go.sum entry / updates to go.mod needed"
tools = ["go"]
match = [
  'missing go\.sum entry for module providing package (?P<package>[^\s;]+)',
  'missing go\.sum entry for go\.mod file',
  'go: updates to go\.mod needed',
]
examples = [
  '''
main.go:6:2: missing go.sum entry for module providing package github.com/gin-gonic/gin (imported by example.com/hello); to add:
	go get example.com/hello
''',
  '''
go: github.com/spf13/cobra@v1.8.0: missing go.sum entry for go.mod file; to add it:
	go mod download github.com/spf13/cobra
''',
  '''
go: updates to go.mod needed; to update it:
	go mod tidy
''',
]
see_also = ["go-package-not-found"]
+++

## What happened

Your `go.mod` and `go.sum` are out of sync with your code. Typically someone edited `go.mod` by hand, merged a branch, bumped a dependency, or forgot to commit `go.sum`. The `go` command won't change these files on its own during a build, so it stops.

## Fix

Let Go bring both files up to date:

```sh
go mod tidy
```

Then build again, and commit both `go.mod` and `go.sum`.

If the error names a package, like `{package}`, and you only want to add that one:

```sh
go get {package}
```

If this happens in CI but not locally, you probably have changes to `go.sum` that aren't committed. Run `go mod tidy` locally, commit, and push. Many CI setups also run `go mod tidy` and fail if it changes anything.

If you vendor dependencies (`vendor/` folder), run `go mod vendor` after `go mod tidy`.

## Why

Builds run with `-mod=readonly` by default, so `go build` and `go test` refuse to edit `go.mod` or `go.sum`. `go.sum` holds a checksum for every module your build needs, and Go won't use a module it can't verify.
