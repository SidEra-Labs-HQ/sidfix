+++
id = "go-no-go-mod"
title = "go.mod file not found / cannot find main module"
tools = ["go"]
match = [
  'go: go\.mod file not found in current directory or any parent directory',
  'go: cannot find main module',
]
examples = [
  '''
go: go.mod file not found in current directory or any parent directory; see 'go help modules'
''',
  '''
go: cannot find main module, but found .git/config in /home/sam/hello
	to create a module there, run:
	go mod init
''',
]
+++

## What happened

You ran `go build`, `go run .`, `go test` or `go get` in a folder that isn't part of a Go module. There's no `go.mod` here or in any parent folder. This often happens with a brand new project, or when you're one folder too high or too low in the tree.

## Fix

If you're in the wrong folder, `cd` into the one that has `go.mod` and run the command again.

If this is a new project, create the module:

```sh
go mod init example.com/hello
go mod tidy
```

Use your repo path as the module name if you have one, for example `github.com/you/hello`.

If you have several modules in one folder tree and want to work on them together, create a workspace in the parent folder:

```sh
go work init ./api ./worker
```

Don't set `GO111MODULE=off` to get around this. GOPATH mode is legacy and many current tools no longer support it.

## Why

Since Go 1.16, the `go` command works in module mode by default. It needs a `go.mod` file to know your module path, Go version and dependencies.
