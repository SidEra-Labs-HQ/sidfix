+++
id = "ssh-unprotected-private-key"
title = "UNPROTECTED PRIVATE KEY FILE (bad permissions)"
tools = ["ssh", "git", "scp"]
match = [
  'WARNING: UNPROTECTED PRIVATE KEY FILE!',
  "Permissions (?:0\\d{3} )?for '(?P<file>[^']+)' are too open",
  'Load key "(?P<file>[^"]+)": bad permissions',
]
examples = [
  '''
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@         WARNING: UNPROTECTED PRIVATE KEY FILE!          @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
Permissions 0644 for '/home/dev/.ssh/id_ed25519' are too open.
It is required that your private key files are NOT accessible by others.
This private key will be ignored.
Load key "/home/dev/.ssh/id_ed25519": bad permissions
git@github.com: Permission denied (publickey).
''',
  '''
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@         WARNING: UNPROTECTED PRIVATE KEY FILE!          @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
Permissions for 'C:\\Users\\dev\\.ssh\\id_ed25519' are too open.
It is required that your private key files are NOT accessible by others.
This private key will be ignored.
Load key "C:\\Users\\dev\\.ssh\\id_ed25519": bad permissions
''',
]
see_also = ["ssh-permission-denied-publickey"]
+++

## What happened

Your private key `{file}` can be read by other users, so SSH ignored it. This usually happens after copying keys from another machine, a USB stick, a Windows drive into WSL, or a zip file.

## Fix

macOS / Linux: make the key readable only by you:

```sh
chmod 600 "{file}"
chmod 700 ~/.ssh
```

Windows (PowerShell): remove inherited permissions and grant only your account:

```powershell
icacls "{file}" /inheritance:r
icacls "{file}" /grant:r "$($env:USERNAME):(R)"
```

If `icacls` still lists other users or groups (such as `Users` or `Everyone`), remove them with `icacls "{file}" /remove "Users"`.

WSL with a key on `/mnt/c`: Windows drives ignore `chmod` by default. Copy the key into the Linux home instead (`cp /mnt/c/Users/<you>/.ssh/id_ed25519 ~/.ssh/`) and `chmod 600` it there.

Never fix this by loosening `~/.ssh` further. The check exists because anyone who can read the key can log in as you.

## Why

OpenSSH refuses to use a private key whose file permissions let other users read it, since the key may already be compromised.
