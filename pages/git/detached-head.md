+++
id = "git-detached-head"
title = "You are in 'detached HEAD' state"
tools = ["git"]
match = [
  "You are in 'detached HEAD' state",
  'HEAD detached (?:at|from) (?P<ref>\S+)',
]
examples = [
  '''
Note: switching to 'v2.1.0'.

You are in 'detached HEAD' state. You can look around, make experimental
changes and commit them, and you can discard any commits you make in this
state without impacting any branches by switching back to a branch.

If you want to create a new branch to retain commits you create, you may
do so (now or later) by using -c with the switch command. Example:

  git switch -c <new-branch-name>

Or undo this operation with:

  git switch -

Turn off this advice by setting config variable advice.detachedHead to false

HEAD is now at 4e1c2b7 Release 2.1.0
''',
  '''
HEAD detached at 4e1c2b7
nothing to commit, working tree clean
''',
]
+++

## What happened

You checked out a commit, tag or remote branch directly instead of a local branch. HEAD now points at a commit, not a branch. That's fine for looking around, but new commits you make here belong to no branch and are easy to lose.

## Fix

If you just wanted to look, go back to your branch:

```sh
git switch main
```

If you made commits here and want to keep them, put a branch on them before leaving:

```sh
git switch -c my-fix
```

Already switched away and lost them? Find the commit in the reflog and branch from it:

```sh
git reflog
git branch my-fix <commit-hash>
```

If you meant to work on a remote branch, check it out by its plain name so git creates a tracking branch: `git switch feature/login`, not `git checkout origin/feature/login`.

## Why

A branch is a pointer that moves forward when you commit. In detached HEAD there is no branch to move, so commits only stay reachable while HEAD points at them. Git cleans up unreachable commits eventually.
