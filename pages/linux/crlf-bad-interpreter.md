+++
id = "linux-crlf-bad-interpreter"
title = "bad interpreter ^M (Windows line endings in a script)"
tools = ["bash", "sh", "env", "docker", "git"]
platforms = ["linux", "macos"]
match = [
  '(?P<interpreter>/\S+?)\^M: bad interpreter',
  '\$\x27\\r\x27: command not found',
  'env: .(?P<interpreter>[\w.-]+)\\r.: No such file or directory',
]
examples = [
  '-bash: ./setup.sh: /bin/bash^M: bad interpreter: No such file or directory',
  '''./setup.sh: line 2: $'\r': command not found''',
  '''/usr/bin/env: 'bash\r': No such file or directory''',
]
see_also = ["linux-script-permission-denied", "linux-command-not-found"]
+++

## What happened

The script has Windows line endings (CRLF). Every line ends with an invisible carriage return, `\r`, shown as `^M`. Linux reads the first line as `#!{interpreter}\r` and looks for a program with that `\r` in its name, which doesn't exist. This almost always comes from editing or checking out the file on Windows.

## Fix

Convert the file to Unix line endings:

```sh
sed -i 's/\r$//' script.sh        # Linux
sed -i '' 's/\r$//' script.sh     # macOS
# or, if installed
dos2unix script.sh
```

Stop it from coming back. In the repo, tell git to always check out shell scripts with LF:

```sh
echo '*.sh text eol=lf' >> .gitattributes
git add --renormalize .
git commit -m "Use LF for shell scripts"
```

On Windows, also check your git setting. `core.autocrlf=true` converts files to CRLF on checkout, which breaks scripts that get copied into Linux containers. The `.gitattributes` rule above wins over it.

In VS Code, click `CRLF` in the status bar and switch it to `LF`.

## Why

The kernel takes the shebang line byte for byte. The extra `\r` becomes part of the interpreter path, so the lookup fails with "No such file or directory" even though `/bin/bash` exists. Inside the script, bash treats `\r` as part of each command, hence `$'\r': command not found`.
