+++
id = "npm-eacces"
title = "Permission denied on global install (EACCES)"
tools = ["npm", "npx"]
platforms = ["linux", "macos"]
match = [
  '''EACCES: permission denied, \w+ '(?P<path>[^']*(?:node_modules|\.npm|/bin/)[^']*)''',
]
examples = [
  '''
npm error code EACCES
npm error syscall mkdir
npm error path /usr/local/lib/node_modules/typescript
npm error errno -13
npm error Error: EACCES: permission denied, mkdir '/usr/local/lib/node_modules/typescript'
''',
  '''
npm ERR! Error: EACCES: permission denied, rename '/home/sam/.npm/_cacache/tmp/5a1b2c3d'
''',
]
+++

## What happened

npm tried to write to `{path}` and your user isn't allowed to. This nearly always happens on `npm install -g` when Node was installed from the official installer or a system package, which puts global packages in a root-owned folder like `/usr/local/lib/node_modules`. If the path is inside `~/.npm`, an earlier `sudo npm` left root-owned files in your cache.

## Fix

Best fix: install Node with a version manager. Global packages then live in your home folder and never need root.

```sh
# nvm (https://github.com/nvm-sh/nvm)
nvm install --lts
nvm use --lts
npm install -g <package>
```

If you'd rather keep your current Node, point npm's global folder somewhere you own:

```sh
mkdir -p ~/.npm-global
npm config set prefix ~/.npm-global
echo 'export PATH="$HOME/.npm-global/bin:$PATH"' >> ~/.profile
source ~/.profile
```

Use `~/.zshrc` instead of `~/.profile` if you use zsh.

If the path was in `~/.npm`, give the cache back to your user:

```sh
sudo chown -R "$(id -u):$(id -g)" ~/.npm
```

`sudo npm install -g` also "works", but it runs every package's install scripts as root and leaves more root-owned files behind, which causes this same error next time. Don't make it a habit.

## Why

npm runs as your user. The global prefix chosen by most Node installers belongs to root, so creating folders there fails with `EACCES` (errno -13).
