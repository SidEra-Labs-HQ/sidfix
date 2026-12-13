+++
id = "git-no-upstream-branch"
title = "The current branch has no upstream branch"
tools = ["git"]
match = [
  'fatal: The current branch (?P<branch>\S+) has no upstream branch',
]
examples = [
  '''
fatal: The current branch feature/login has no upstream branch.
To push the current branch and set the remote as upstream, use

    git push --set-upstream origin feature/login

To have this happen automatically for branches without a tracking
upstream, see 'push.autoSetupRemote' in 'git help config'.
''',
]
+++

## What happened

You ran `git push` on a new local branch, `{branch}`, that isn't linked to a branch on the remote yet. Git won't guess where to push it.

## Fix

Push it and set the link in one go:

```sh
git push -u origin {branch}
```

After that, plain `git push` and `git pull` work on this branch.

To skip this step for every new branch from now on (git 2.37+):

```sh
git config --global push.autoSetupRemote true
```

## Why

Each local branch can have an "upstream" remote branch that push and pull use by default. New branches start without one, and with the default `push.default=simple` git refuses to push until it's set.
