+++
id = "node-not-defined-in-es-module-scope"
title = "__dirname / require is not defined in ES module scope"
tools = ["node"]
match = [
  'ReferenceError: (?P<name>__dirname|__filename|require|module|exports) is not defined in ES module scope',
]
examples = [
  '''
file:///home/sam/app/server.js:5
const publicDir = path.join(__dirname, 'public');
                            ^

ReferenceError: __dirname is not defined in ES module scope
    at file:///home/sam/app/server.js:5:29
''',
  '''
ReferenceError: require is not defined in ES module scope, you can use import instead
This file is being treated as an ES module because it has a '.js' file extension and '/home/sam/app/package.json' contains "type": "module". To treat it as a CommonJS script, rename it to use the '.cjs' file extension.
''',
]
see_also = ["node-cannot-use-import-statement", "node-err-require-esm"]
+++

## What happened

Your file runs as an ES module, and `{name}` only exists in CommonJS. This usually happens right after adding `"type": "module"` to `package.json`, renaming a file to `.mjs`, or copying CommonJS code into an ESM project.

## Fix

For `__dirname` and `__filename`, use `import.meta` (Node 20.11 and later):

```js
const dir = import.meta.dirname;
const file = import.meta.filename;
```

On older Node versions:

```js
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
```

For `require`, switch to `import`:

```js
import fs from 'node:fs';
```

If you really need `require` (for example to load a JSON file or a CommonJS-only package), create one:

```js
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
```

For `module.exports` and `exports`, use `export` / `export default`.

If you didn't mean to use ESM at all, remove `"type": "module"` from `package.json`, or rename just this file to `.cjs`.

## Why

In CommonJS, Node wraps each file in a function that provides `require`, `module`, `exports`, `__filename` and `__dirname`. ES modules don't get that wrapper, so those names don't exist there.
