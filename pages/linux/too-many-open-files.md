+++
id = "linux-too-many-open-files"
title = "Too many open files (EMFILE)"
tools = ["node", "python", "java", "go", "nginx", "bash"]
platforms = ["linux", "macos"]
match = [
  '(?i)\btoo many open files\b',
]
examples = [
  'OSError: [Errno 24] Too many open files',
  '''Error: EMFILE: too many open files, open '/home/dev/app/node_modules/lodash/package.json'''',
  'http: Accept error: accept tcp [::]:8080: accept4: too many open files; retrying in 1s',
  'java.io.IOException: Too many open files',
]
+++

## What happened

The process hit its limit on open file descriptors. Every open file, socket and pipe counts. Either the limit is low (1024 is a common default), or the program is leaking: opening files or connections and never closing them.

## Fix

Check the current limits:

```sh
ulimit -n                         # soft limit for this shell
cat /proc/<PID>/limits | grep "open files"
ls /proc/<PID>/fd | wc -l         # how many it has open right now
```

Raise the limit for the current shell, then rerun the program from it:

```sh
ulimit -n 65535
```

The soft limit can only go up to the hard limit (`ulimit -Hn`). To make it permanent:

- systemd service: add `LimitNOFILE=65535` under `[Service]`, then `sudo systemctl daemon-reload && sudo systemctl restart <service>`.
- Login sessions: add lines to `/etc/security/limits.conf`, for example `youruser soft nofile 65535` and `youruser hard nofile 65535`, then log in again.
- Docker: `docker run --ulimit nofile=65535:65535 ...`.
- macOS: `ulimit -n` works per shell; the system cap is `sysctl kern.maxfilesperproc`.

If the count in `/proc/<PID>/fd` keeps climbing under steady load, raising the limit only delays the crash. Find the leak: files opened without `with` / `close()`, HTTP clients created per request, or responses whose bodies are never read and closed.

## Why

The kernel gives each process a fixed number of file descriptors. When they're all used, calls like `open` and `accept` fail with `EMFILE`, which every language reports as "too many open files".
