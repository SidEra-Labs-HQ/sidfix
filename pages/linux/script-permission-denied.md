+++
id = "linux-script-permission-denied"
title = "Permission denied when running a script"
tools = ["bash", "sh", "zsh", "dash"]
platforms = ["linux", "macos"]
match = [
  'bash: (?P<command>\.{0,2}/\S+): Permission denied',
  'zsh: permission denied: (?P<command>\S+)',
  'sh: \d+: (?P<command>\S+): Permission denied',
]
examples = [
  'bash: ./deploy.sh: Permission denied',
  'zsh: permission denied: ./run.sh',
  '/bin/sh: 1: ./entrypoint.sh: Permission denied',
]
see_also = ["linux-crlf-bad-interpreter"]
+++

## What happened

You tried to run `{command}` directly, but the file isn't marked as executable. This is normal for a script you just wrote, downloaded, or checked out from a repo where the executable bit was never committed.

## Fix

Give yourself permission to execute it:

```sh
chmod +x {command}
{command}
```

Or run it through the interpreter, which doesn't need the executable bit:

```sh
bash {command}
```

If it's in a git repo, commit the bit so it works for everyone, including CI and Docker builds:

```sh
git update-index --chmod=+x {command}
git commit -m "Make script executable"
```

In a Dockerfile, use `COPY --chmod=755 entrypoint.sh /entrypoint.sh` or add `RUN chmod +x /entrypoint.sh`.

If `chmod +x` didn't help, the filesystem may be mounted `noexec` (common for `/tmp`, USB drives and some shared folders). Check with `mount | grep noexec` and move the script, or run it with `bash` as above.

Note that `sudo echo x > /root/file` gives the same `Permission denied` for a different reason: the redirect runs as you, not root. Use `echo x | sudo tee /root/file` instead.

Don't `chmod 777` it. `+x` is all you need, and 777 lets any user on the machine rewrite the script.

## Why

Running a file as `./script` asks the kernel to execute it, and the kernel refuses unless the execute bit is set. `bash script` only needs read permission, because bash is the program being executed.
