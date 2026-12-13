+++
id = "node-enospc-file-watchers"
title = "System limit for number of file watchers reached (ENOSPC)"
tools = ["node", "npm", "webpack", "vite", "next", "jest", "nodemon"]
platforms = ["linux"]
match = [
  '''ENOSPC: System limit for number of file watchers reached(?:, watch '(?P<path>[^']*))?''',
]
examples = [
  '''
node:internal/fs/watchers:247
    const error = new UVException({
                  ^

Error: ENOSPC: System limit for number of file watchers reached, watch '/home/sam/app/src'
    at FSWatcher.<computed> (node:internal/fs/watchers:247:19)
''',
]
+++

## What happened

A dev server or test watcher tried to watch your files for changes and hit Linux's limit on inotify watches. Each watched file or folder uses one. Big projects with large `node_modules`, or several watchers running at once (an editor, a dev server and Jest), use up the default limit fast. It has nothing to do with disk space despite the `ENOSPC` name.

## Fix

Raise the limit for the current session:

```sh
sudo sysctl fs.inotify.max_user_watches=524288
```

Make it permanent:

```sh
echo 'fs.inotify.max_user_watches=524288' | sudo tee /etc/sysctl.d/99-inotify.conf
sudo sysctl --system
```

Check the current value with `cat /proc/sys/fs/inotify/max_user_watches`.

It also helps to stop watching things that never change. Most tools let you ignore `node_modules`, `dist` and `.git`, for example `server.watch.ignored` in Vite or `watchOptions.ignored` in webpack. Closing other watchers (extra editor windows, old dev servers) frees watches too.

In Docker or WSL, run the `sysctl` command on the host (or in the WSL distro). Containers share the host's limit.

## Why

Linux tracks file changes with inotify and limits how many watches one user can have. When the limit is reached, the kernel returns `ENOSPC` ("no space left"), which Node reports as this error.
