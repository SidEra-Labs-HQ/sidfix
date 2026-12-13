+++
id = "git-merge-conflict"
title = "Merge conflict (CONFLICT content)"
tools = ["git"]
match = [
  'CONFLICT \([^)]+\): Merge conflict in (?P<file>\S+)',
  'Automatic merge failed; fix conflicts and then commit the result',
]
examples = [
  '''
Auto-merging src/app.js
CONFLICT (content): Merge conflict in src/app.js
Automatic merge failed; fix conflicts and then commit the result.
''',
  '''
Auto-merging README.md
CONFLICT (add/add): Merge conflict in README.md
error: could not apply 9c41e2a... Update readme
hint: Resolve all conflicts manually, mark them as resolved with
hint: "git add/rm <conflicted_files>", then run "git rebase --continue".
hint: You can instead skip this commit: run "git rebase --skip".
hint: To abort and get back to the state before "git rebase", run "git rebase --abort".
''',
]
+++

## What happened

You merged, pulled, rebased or cherry-picked, and both sides changed the same lines of `{file}`. Git can't decide which version wins, so it stopped and left the choice to you.

## Fix

See which files need attention:

```sh
git status
```

Open `{file}` and look for the conflict markers:

```
<<<<<<< HEAD
your version
=======
their version
>>>>>>> other-branch
```

Edit the block to what the code should be and delete the three marker lines. Then mark it resolved and finish:

```sh
git add {file}
git commit              # for a merge or pull
git rebase --continue   # for a rebase
```

`git mergetool`, or the conflict view in VS Code or your IDE, makes this easier for big files.

Want to back out and try later? This puts everything back as it was before the command:

```sh
git merge --abort       # or: git rebase --abort
```

## Why

Git merges line by line. When both branches edited the same region since their common ancestor, there's no safe automatic answer, so it writes both versions into the file and waits for you.
