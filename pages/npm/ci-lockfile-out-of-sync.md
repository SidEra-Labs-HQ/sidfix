+++
id = "npm-ci-lockfile-out-of-sync"
title = "npm ci: package.json and package-lock.json are out of sync"
tools = ["npm"]
match = [
  'can only install packages when your package\.json and package-lock\.json (?:or npm-shrinkwrap\.json )?are in sync',
]
examples = [
  '''
npm error code EUSAGE
npm error
npm error `npm ci` can only install packages when your package.json and package-lock.json or npm-shrinkwrap.json are in sync. Please update your lock file with `npm install` before continuing.
npm error
npm error Missing: typescript@5.4.5 from lock file
''',
  '''
npm ERR! cipm can only install packages when your package.json and package-lock.json or npm-shrinkwrap.json are in sync. Please update your lock file with `npm install` before continuing.
''',
]
+++

## What happened

`npm ci` installs exactly what's in `package-lock.json` and refuses to change it. Someone edited `package.json` (added, removed or bumped a dependency) without committing an updated lock file, so the two disagree. This usually shows up in CI or a Docker build right after a dependency change. The `Missing:` or `Invalid:` lines tell you which packages differ.

## Fix

On your machine, regenerate the lock file and commit it:

```sh
npm install
git add package-lock.json
git commit -m "Update lock file"
```

If the lock file is fine locally but CI still fails, check these:

- Same npm major version locally and in CI (`npm -v`). Different versions can write different lock files.
- Same flags. If you installed with `--legacy-peer-deps`, CI needs it too, ideally through a committed `.npmrc`.
- The lock file is actually committed and not in `.gitignore` or `.dockerignore`.

If the lock file is badly tangled (merge conflicts, many `Invalid:` lines), rebuild it from scratch:

```sh
rm -rf node_modules package-lock.json   # macOS / Linux
npm install
```

```powershell
Remove-Item -Recurse -Force node_modules, package-lock.json   # Windows
npm install
```

This may pull newer versions within your ranges, so run your tests before committing.

## Why

`npm ci` is meant for reproducible installs, so it never rewrites the lock file. If `package.json` asks for something the lock file doesn't contain, it can't install without changing the lock, and it exits with `EUSAGE` instead.
