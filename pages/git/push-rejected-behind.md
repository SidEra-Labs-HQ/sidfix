+++
id = "git-push-rejected-behind"
title = "Push rejected: remote has commits you don't have (non-fast-forward)"
tools = ["git"]
match = [
  '! \[rejected\]\s+(?P<branch>\S+) -> \S+ \((?:non-fast-forward|fetch first)\)',
  'Updates were rejected because the tip of your current branch is behind',
  'Updates were rejected because the remote contains work that you do\s+(?:hint:\s+)?not\s+(?:hint:\s+)?have locally',
]
examples = [
  '''
To github.com:acme/webapp.git
 ! [rejected]        main -> main (non-fast-forward)
error: failed to push some refs to 'github.com:acme/webapp.git'
hint: Updates were rejected because the tip of your current branch is behind
hint: its remote counterpart. If you want to integrate the remote changes,
hint: use 'git pull' before pushing again.
hint: See the 'Note about fast-forwards' in 'git push --help' for details.
''',
  '''
To https://github.com/acme/webapp.git
 ! [rejected]        feature/login -> feature/login (fetch first)
error: failed to push some refs to 'https://github.com/acme/webapp.git'
hint: Updates were rejected because the remote contains work that you do not
hint: have locally. This is usually caused by another repository pushing to
hint: the same ref. If you want to integrate the remote changes, use
hint: 'git pull' before pushing again.
hint: See the 'Note about fast-forwards' in 'git push --help' for details.
''',
]
see_also = ["git-divergent-branches", "git-unrelated-histories"]
+++

## What happened

Someone (or you, from another machine or the GitHub web editor) pushed commits to `{branch}` that you don't have locally. Git refuses to push because your push would throw those commits away.

## Fix

Pull the remote work in first, then push:

```sh
git pull --rebase origin {branch}
git push origin {branch}
```

Use `git pull --no-rebase` instead if you'd rather get a merge commit. If the pull stops with conflicts, fix the files, `git add` them, then `git rebase --continue` (or `git commit` for a merge).

If you rewrote history on purpose (amend, rebase, squash) and the remote commits are your own old versions, overwrite them, but only after checking nobody else pushed there:

```sh
git push --force-with-lease origin {branch}
```

Don't use plain `--force`. It deletes whatever is on the remote branch, including other people's commits, without asking. `--force-with-lease` refuses if the remote moved since your last fetch.

## Why

A push may only move a remote branch forward. If the remote branch has commits that aren't in your history, the update isn't a fast-forward and git rejects it.
