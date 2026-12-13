+++
id = "npm-enoent-package-json"
title = "No package.json in this folder (ENOENT)"
tools = ["npm"]
match = [
  '''ENOENT: no such file or directory, open '(?P<path>[^']*package\.json)''',
]
examples = [
  '''
npm error code ENOENT
npm error syscall open
npm error path /home/sam/projects/package.json
npm error errno -2
npm error enoent Could not read package.json: Error: ENOENT: no such file or directory, open '/home/sam/projects/package.json'
npm error enoent This is related to npm not being able to find a file.
''',
  '''
npm ERR! enoent ENOENT: no such file or directory, open 'C:\Users\sam\Desktop\package.json'
''',
]
+++

## What happened

You ran an npm command like `npm install`, `npm start` or `npm run dev` in a folder that has no `package.json`. npm looked for `{path}` and it isn't there. Most of the time you're one folder too high, for example right after `git clone` without `cd`-ing into the new folder.

## Fix

Go into the project folder, the one that contains `package.json`:

```sh
ls            # macOS / Linux
cd my-project
npm install
```

```powershell
Get-ChildItem   # Windows
cd my-project
npm install
```

If you're starting a new project and there really is no `package.json` yet, create one:

```sh
npm init -y
```

In a monorepo, run the command from the root or the package folder, or point at the workspace: `npm run dev -w <workspace>`.

## Why

Every npm project command reads `package.json` from the current directory. If it can't open the file, the OS returns `ENOENT` ("no such entry") and npm stops.
