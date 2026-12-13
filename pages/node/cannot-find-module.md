+++
id = "node-cannot-find-module"
title = "Cannot find module (MODULE_NOT_FOUND / ERR_MODULE_NOT_FOUND)"
tools = ["node", "npm", "npx"]
match = [
  '''Error: Cannot find module '(?P<module>[^']+)''',
  '''\[ERR_MODULE_NOT_FOUND\]: Cannot find (?:package|module) '(?P<module>[^']+)''',
]
examples = [
  '''
node:internal/modules/cjs/loader:1228
  throw err;
  ^

Error: Cannot find module 'express'
Require stack:
- /home/sam/app/server.js
    at Module._resolveFilename (node:internal/modules/cjs/loader:1225:15)
{
  code: 'MODULE_NOT_FOUND',
  requireStack: [ '/home/sam/app/server.js' ]
}
''',
  '''
node:internal/modules/run_main:123
    triggerUncaughtException(
    ^

Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'dotenv' imported from /home/sam/app/index.js
''',
  '''
Error: Cannot find module 'C:\Users\sam\app\dist\index.js'
''',
]
+++

## What happened

Node tried to load `{module}` and couldn't find it. If that's a package name, it isn't installed in this project, usually because `npm install` hasn't been run since cloning or pulling. If it's a file path, the file doesn't exist at that path: a typo, a missing build step, or you ran `node` from the wrong folder.

## Fix

If `{module}` is a package, install the project's dependencies:

```sh
npm install
```

If it still fails, it's probably not listed in `package.json`. Add it:

```sh
npm install {module}
```

If `{module}` is a path to your own file:

- Check that the file exists. For `dist/` or `build/` paths, run the build first (`npm run build`).
- Run the command from the project root, or use a path relative to the script.
- In ES modules (`import`), relative imports need the full file name with extension: `import x from './utils.js'`, not `'./utils'`.

If a stale `node_modules` is the problem, reinstall cleanly:

```sh
rm -rf node_modules && npm install   # macOS / Linux
```

```powershell
Remove-Item -Recurse -Force node_modules; npm install   # Windows
```

## Why

`require()` and `import` look for packages in `node_modules` folders walking up from the importing file, and for paths relative to it. When nothing matches, Node throws `MODULE_NOT_FOUND` (CommonJS) or `ERR_MODULE_NOT_FOUND` (ES modules).
