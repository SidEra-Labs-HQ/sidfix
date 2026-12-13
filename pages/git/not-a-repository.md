+++
id = "git-not-a-repository"
title = "Not a git repository"
tools = ["git"]
match = [
  'fatal: not a git repository\b',
]
examples = [
  'fatal: not a git repository (or any of the parent directories): .git',
  'fatal: not a git repository (or any parent up to mount point /mnt)',
  'fatal: not a git repository: /home/dev/webapp/.git/worktrees/hotfix',
]
+++

## What happened

You ran a git command in a folder that isn't inside a git repository. Most often you're just in the wrong directory, for example one level above the project after cloning.

## Fix

Check where you are and move into the project:

```sh
pwd                 # macOS / Linux (Get-Location on Windows)
cd webapp
git status
```

If this folder is meant to be a new repository, create it:

```sh
git init
```

If you cloned somewhere and the `.git` folder is gone (deleted, or a copy that skipped hidden files), clone again rather than trying to repair it.

If the message names a path like `.git/worktrees/...` or a `.git` file, the folder is a worktree or submodule whose main repository moved or was deleted. Run `git worktree prune` from the main repo, or re-create the worktree.

## Why

Git looks for a `.git` directory in the current folder and each parent. If it reaches the filesystem root (or a mount boundary) without finding one, there's no repository to work on.
