+++
id = "git-dubious-ownership"
title = "Detected dubious ownership in repository (safe.directory)"
tools = ["git"]
match = [
  "fatal: detected dubious ownership in repository at '(?P<path>[^']+)'",
]
examples = [
  '''
fatal: detected dubious ownership in repository at '/workspace/webapp'
To add an exception for this directory, call:

	git config --global --add safe.directory /workspace/webapp
''',
  '''
fatal: detected dubious ownership in repository at 'D:/projects/webapp'
'D:/projects/webapp' is owned by:
	BUILTIN/Administrators (S-1-5-32-544)
but the current user is:
	DESKTOP-7K2/dev (S-1-5-21-1004336348-1177238915-682003330-1001)
To add an exception for this directory, call:

	git config --global --add safe.directory D:/projects/webapp
''',
]
+++

## What happened

The repository at `{path}` is owned by a different user than the one running git. Common causes: a Docker container or CI job running as root on a mounted folder, a repo created with `sudo`, or on Windows, a folder on another drive created by an admin or copied from an old install.

## Fix

If you trust this repository, mark it safe:

```sh
git config --global --add safe.directory '{path}'
```

Better, if the folder is yours, fix the ownership so the exception isn't needed:

```sh
# macOS / Linux
sudo chown -R "$(id -un)" '{path}'
```

```powershell
# Windows (run as admin)
takeown /F "{path}" /R /D Y
```

In a Docker or CI job, either run as the same user that owns the checkout, or add the `safe.directory` line in the job. Avoid `safe.directory '*'` on shared machines: it turns the check off for every folder.

## Why

Since git 2.35.2, git refuses to run in a repository owned by someone else, because a malicious `.git/config` there could run commands as you (CVE-2022-24765).
