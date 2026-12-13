+++
id = "go-package-not-found"
title = "no required module provides package / package is not in std"
tools = ["go"]
match = [
  'no required module provides package (?P<package>[^\s;]+)',
  'package (?P<package>\S+) is not in std',
  'package (?P<package>\S+) is not in GOROOT',
  'cannot find package "(?P<package>[^"]+)" in any of',
]
examples = [
  '''
main.go:6:2: no required module provides package github.com/google/uuid; to add it:
	go get github.com/google/uuid
''',
  'main.go:7:2: package hello/utils is not in std (/usr/local/go/src/hello/utils)',
  'main.go:4:2: package utils is not in GOROOT (/usr/local/go/src/utils)',
]
see_also = ["go-mod-tidy-needed", "go-no-go-mod"]
+++

## What happened

Your code imports `{package}`, and Go can't find it in your module's dependencies or in the standard library. Either it's a third-party package you haven't added yet, or it's one of your own packages and the import path is wrong.

## Fix

If it's a third-party package, add it:

```sh
go get {package}
# or add everything your imports need at once:
go mod tidy
```

If it's your own package, the import path must start with the module path from your `go.mod`. Check it:

```sh
head -1 go.mod
```

If that says `module github.com/you/hello` and your package lives in `./utils`, import it as:

```go
import "github.com/you/hello/utils"
```

not `"utils"` or `"hello/utils"`.

"is not in std" means the first part of the path has no dot, so Go looked for it in the standard library. Check for a typo in a standard package name (`"strings"`, not `"string"`), or fix the path as above.

## Why

In module mode, Go resolves imports in three places only: the standard library, your own module (by its module path), and modules listed in `go.mod`. It doesn't search folders relative to the current file.
