+++
id = "git-src-refspec-no-match"
title = "src refspec does not match any"
tools = ["git"]
match = [
  'error: src refspec (?P<branch>\S+) does not match any',
]
examples = [
  '''
error: src refspec main does not match any
error: failed to push some refs to 'github.com:acme/webapp.git'
''',
  "error: src refspec master does not match any",
]
+++

## What happened

You pushed `{branch}`, but there's no local branch with that name. Two usual reasons: the repo has no commits yet, or your branch is called something else (`master` vs `main`).

## Fix

See what branches you actually have:

```sh
git branch
git status
```

No commits yet? Commit something first:

```sh
git add .
git commit -m "Initial commit"
git push -u origin {branch}
```

Branch has a different name? Push the one you have, or rename it:

```sh
git push -u origin master          # push the existing name
# or
git branch -m master {branch}      # rename locally, then
git push -u origin {branch}
```

Also check spelling and case: `Main` and `main` are different branches.

## Why

The left side of a push refspec must name something that exists locally. A fresh `git init` has no branch until the first commit, and older git versions call the default branch `master`.
