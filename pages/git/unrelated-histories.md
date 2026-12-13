+++
id = "git-unrelated-histories"
title = "Refusing to merge unrelated histories"
tools = ["git"]
match = [
  'fatal: refusing to merge unrelated histories',
]
examples = [
  '''
From github.com:acme/webapp
 * branch            main       -> FETCH_HEAD
fatal: refusing to merge unrelated histories
''',
]
see_also = ["git-push-rejected-behind"]
+++

## What happened

You tried to pull or merge two branches that share no common commit. The classic case: you ran `git init` and committed locally, then created the GitHub repo with a README or license, and now you're pulling it in.

## Fix

If that's your case, and you do want both sets of files, allow the merge once:

```sh
git pull origin main --allow-unrelated-histories
```

Resolve any conflicts (often just `README.md`), commit, then push.

If you didn't expect this, stop and check the remote first. You may be pointing at the wrong repository:

```sh
git remote -v
```

Fix a wrong URL with `git remote set-url origin <correct-url>`.

## Why

Git merges by finding a shared ancestor commit. Two repos started separately have none, and since Git 2.9 it refuses to glue them together unless you say so, because it's usually a mistake.
