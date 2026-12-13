+++
id = "git-password-auth-removed"
title = "GitHub HTTPS authentication failed (password authentication removed)"
tools = ["git", "github"]
match = [
  'Support for password authentication was removed on August 13, 2021',
  'Password authentication is not supported for Git operations',
  "fatal: Authentication failed for '(?P<url>https?://[^']+)'",
]
examples = [
  '''
remote: Support for password authentication was removed on August 13, 2021.
remote: Please see https://docs.github.com/get-started/getting-started-with-git/about-remote-repositories#cloning-with-https-urls for information on currently recommended modes of authentication.
fatal: Authentication failed for 'https://github.com/acme/webapp.git/'
''',
  '''
remote: Invalid username or token. Password authentication is not supported for Git operations.
fatal: Authentication failed for 'https://github.com/acme/webapp.git/'
''',
  "fatal: Authentication failed for 'https://gitlab.com/acme/webapp.git/'",
]
see_also = ["ssh-permission-denied-publickey"]
+++

## What happened

Git sent a username and password (or an expired token) over HTTPS and the server said no. GitHub stopped accepting account passwords for git in 2021. You need a token or SSH instead.

## Fix

Easiest: let GitHub CLI or Git Credential Manager log you in through the browser and store a token:

```sh
gh auth login          # pick HTTPS, then "Login with a web browser"
gh auth setup-git
```

Git for Windows ships Git Credential Manager, which opens a browser sign-in on the next push.

If an old password is cached, git will keep sending it. Remove it, then push again to get a fresh prompt:

```sh
# macOS
printf "protocol=https\nhost=github.com\n\n" | git credential-osxkeychain erase
```

```powershell
# Windows: Control Panel > Credential Manager > Windows Credentials,
# remove the git:https://github.com entry. Or:
cmdkey /delete:git:https://github.com
```

Without those tools, create a personal access token at GitHub > Settings > Developer settings > Personal access tokens, and paste it when git asks for a password.

Or switch the remote to SSH if you have a key set up:

```sh
git remote set-url origin git@github.com:OWNER/REPO.git
```

## Why

The server rejected the credentials for {url}. On GitHub that's almost always because a plain account password was used, or a saved token expired or lacks the `repo` scope.
