+++
id = "ssh-permission-denied-publickey"
title = "Permission denied (publickey)"
tools = ["ssh", "git", "github"]
match = [
  '(?:(?:\S+@)?(?P<host>[\w.-]+): )?Permission denied \([^)]*publickey[^)]*\)',
]
examples = [
  '''
git@github.com: Permission denied (publickey).
fatal: Could not read from remote repository.

Please make sure you have the correct access rights
and the repository exists.
''',
  'deploy@203.0.113.10: Permission denied (publickey,gssapi-keyex,gssapi-with-mic).',
]
see_also = ["ssh-unprotected-private-key", "git-password-auth-removed"]
+++

## What happened

The server at {host} only accepts key login, and none of the keys your SSH client offered were accepted. Usually you have no key yet, the key isn't loaded, or its public half was never added to the server (or your GitHub account).

## Fix

Check whether you have a key:

```sh
ls ~/.ssh/*.pub
```

```powershell
dir $HOME\.ssh\*.pub     # Windows
```

No key? Make one (press Enter to accept the default path, and set a passphrase):

```sh
ssh-keygen -t ed25519 -C "you@example.com"
```

Add the public key (`~/.ssh/id_ed25519.pub`, never the file without `.pub`) where it's needed:

- GitHub: Settings > SSH and GPG keys > New SSH key, paste the contents.
- A server: `ssh-copy-id user@{host}`, or append it to `~/.ssh/authorized_keys` there.

Make sure the agent has the key loaded:

```sh
ssh-add ~/.ssh/id_ed25519
```

On Windows, start the agent first with `Get-Service ssh-agent | Set-Service -StartupType Manual; Start-Service ssh-agent` in an admin PowerShell.

Then test. `-v` shows which keys were offered and why they failed:

```sh
ssh -T git@github.com
ssh -v user@{host}
```

Also check the username: GitHub always wants `git@github.com`, not your GitHub username. If the key works for `ssh -T` but git still fails, your account may lack access to that repository.

## Why

SSH tried each key it had and the server rejected all of them. `publickey` in the parentheses is the list of login methods the server still allows, so password login isn't an option.
