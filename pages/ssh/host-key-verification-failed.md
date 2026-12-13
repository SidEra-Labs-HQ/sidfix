+++
id = "ssh-host-key-verification-failed"
title = "Host key verification failed (unknown host)"
tools = ["ssh", "git", "scp"]
match = [
  'No \w+ host key is known for (?P<host>\S+) and you have requested strict checking',
  "The authenticity of host '(?P<host>[^' ]+)[^']*' can't be established",
  '(?m)^Host key verification failed\.',
]
examples = [
  '''
No ED25519 host key is known for github.com and you have requested strict checking.
Host key verification failed.
fatal: Could not read from remote repository.

Please make sure you have the correct access rights
and the repository exists.
''',
  '''
The authenticity of host 'gitlab.example.com (203.0.113.25)' can't be established.
ED25519 key fingerprint is SHA256:Xq3pVb0m1fT6r9KcY2eHnW8sLdJ4uA7zQ5gN1oP0iRk.
This key is not known by any other names.
Are you sure you want to continue connecting (yes/no/[fingerprint])? no
Host key verification failed.
''',
]
see_also = ["ssh-host-key-changed"]
+++

## What happened

SSH has never seen the host key for {host} and couldn't ask you to confirm it, or you answered no. This happens on the first connection from a new machine, a fresh Docker image, or a CI job, where nothing is in `~/.ssh/known_hosts` yet and there's no terminal to answer the prompt.

## Fix

On your own machine, connect once interactively, check the fingerprint, and type `yes`:

```sh
ssh -T git@{host}
```

In CI or a Dockerfile, add the host's key to `known_hosts` before the first git or ssh command:

```sh
mkdir -p ~/.ssh
ssh-keyscan -t ed25519 {host} >> ~/.ssh/known_hosts
```

`ssh-keyscan` trusts whatever answers on the network at that moment. For GitHub, compare the result with the fingerprints in GitHub's docs, or better, store the known key line as a CI secret or file and write that instead of scanning on every run.

On Windows, use `$HOME\.ssh\known_hosts` with the same `ssh-keyscan` command in PowerShell.

Don't set `StrictHostKeyChecking no` to make it go away. It removes protection against connecting to an impostor.

## Why

SSH only connects to hosts whose key it already trusts or that you approve. With strict checking on, or with no terminal to ask, an unknown key means it stops.
