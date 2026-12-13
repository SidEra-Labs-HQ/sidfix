+++
id = "git-github-large-file"
title = "GitHub rejects push: file exceeds 100 MB limit (GH001)"
tools = ["git", "github"]
match = [
  '''File (?P<file>.+?) is [\d.]+ MB; this exceeds GitHub's file size limit of 100\.00 MB''',
  'GH001: Large files detected',
]
examples = [
  '''
remote: error: Trace: 6a1f0c9b2e7d4a3f8c5b1e0d9a7f6c4b2e1d0a9f8c7b6a5e4d3c2b1a0f9e8d7c
remote: error: See https://gh.io/lfs for more information.
remote: error: File data/model.bin is 123.45 MB; this exceeds GitHub's file size limit of 100.00 MB
remote: error: GH001: Large files detected. You may want to try Git Large File Storage - https://git-lfs.github.com.
To github.com:acme/webapp.git
 ! [remote rejected] main -> main (pre-receive hook declined)
error: failed to push some refs to 'github.com:acme/webapp.git'
''',
]
+++

## What happened

One of the commits you're pushing contains `{file}`, which is over GitHub's 100 MB per-file limit. GitHub rejected the whole push. Deleting the file in a new commit doesn't help, because the big file is still in the older commit.

## Fix

If the file was added in your last commit, remove it from that commit and keep it on disk:

```sh
git rm --cached "{file}"
echo "{file}" >> .gitignore
git add .gitignore
git commit --amend --no-edit
git push
```

If it was added a few commits back, rewrite those local commits so it never existed. `git filter-repo` is the safe tool for this (install it with `pip install git-filter-repo`):

```sh
git filter-repo --invert-paths --path "{file}"
```

filter-repo removes the `origin` remote as a safety step. Add it back with `git remote add origin <url>`, then push. If any of the rewritten commits were already pushed, you'll need `git push --force-with-lease`, and anyone else on the branch has to re-clone or reset. Make a backup copy of the repo first.

If you really need the file versioned, track it with Git LFS, then rewrite the history into LFS:

```sh
git lfs install
git lfs migrate import --include="{file}"
git push
```

## Why

GitHub blocks any file over 100 MB in a regular git push, and it checks every commit being pushed, not only the latest one.
