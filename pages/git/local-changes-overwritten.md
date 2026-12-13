+++
id = "git-local-changes-overwritten"
title = "Your local changes would be overwritten by merge or checkout"
tools = ["git"]
match = [
  'Your local changes to the following files would be overwritten by (?P<action>merge|checkout|switch|rebase)',
  'The following untracked working tree files would be overwritten by (?P<action>merge|checkout|switch|rebase)',
]
examples = [
  '''
Updating 3f2a9c1..8b7e4d0
error: Your local changes to the following files would be overwritten by merge:
	src/config.js
Please commit your changes or stash them before you merge.
Aborting
''',
  '''
error: Your local changes to the following files would be overwritten by checkout:
	package-lock.json
Please commit your changes or stash them before you switch branches.
Aborting
''',
  '''
error: The following untracked working tree files would be overwritten by checkout:
	.env.example
Please move or remove them before you switch branches.
Aborting
''',
]
+++

## What happened

You have uncommitted edits to files that the {action} also needs to change. Git stopped before touching anything so your edits aren't lost. Usually you ran `git pull` or switched branches with work still in progress.

## Fix

Keep your changes by stashing them, run the command again, then bring them back:

```sh
git stash push -u -m "wip"
git pull            # or: git switch <branch>
git stash pop
```

If `stash pop` reports conflicts, fix the files and `git add` them. The stash is kept until you `git stash drop` it, so nothing is lost.

If the changes are worth keeping as a commit, commit them instead of stashing.

If you really don't want those edits (for example a lock file your tooling rewrote), discard just those files. This throws away your local edits to them for good:

```sh
git restore src/config.js
```

For the "untracked working tree files" version, move or rename the listed files out of the way, then retry.

## Why

A merge or checkout writes new versions of files into your working tree. If a file has edits git hasn't saved anywhere, overwriting it would destroy them, so git aborts instead.
