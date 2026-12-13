+++
id = "git-divergent-branches"
title = "Need to specify how to reconcile divergent branches"
tools = ["git"]
match = [
  'fatal: Need to specify how to reconcile divergent branches',
  'You have divergent branches and need to specify how to reconcile them',
]
examples = [
  '''
hint: You have divergent branches and need to specify how to reconcile them.
hint: You can do so by running one of the following commands sometime before
hint: your next pull:
hint:
hint:   git config pull.rebase false  # merge
hint:   git config pull.rebase true   # rebase
hint:   git config pull.ff only       # fast-forward only
hint:
hint: You can replace "git config" with "git config --global" to set a default
hint: preference for all repositories. You can also pass --rebase, --no-rebase,
hint: or --ff-only on the command line to override the configured default per
hint: invocation.
fatal: Need to specify how to reconcile divergent branches.
''',
]
see_also = ["git-push-rejected-behind"]
+++

## What happened

You ran `git pull`, and both your branch and the remote branch have new commits. Git needs to combine them but you haven't told it whether to merge or rebase, so it stopped. Nothing was changed.

## Fix

Pick one for this pull:

```sh
git pull --rebase     # replay your commits on top of the remote ones (linear history)
git pull --no-rebase  # make a merge commit
```

Then set a default so you don't see this again. Rebase is a common choice for personal branches:

```sh
git config --global pull.rebase true
```

Or, if you never want pull to create merges or rewrite anything, use `git config --global pull.ff only` and handle divergence by hand when it happens.

## Why

Older git silently made a merge commit on every diverged pull. Git 2.27 started warning about it, and current versions refuse until you pick a strategy.
