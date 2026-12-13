+++
id = "node-cannot-use-import-statement"
title = "Cannot use import statement outside a module"
tools = ["node", "jest", "ts-node", "mocha"]
match = [
  'SyntaxError: Cannot use import statement outside a module',
]
examples = [
  '''
(node:24816) Warning: To load an ES module, set "type": "module" in the package.json or use the .mjs extension.
(Use `node --trace-warnings ...` to show where the warning was created)
/home/sam/app/index.js:1
import express from 'express';
^^^^^^

SyntaxError: Cannot use import statement outside a module
''',
  '''
    Jest encountered an unexpected token

    Details:

    /home/sam/app/node_modules/lodash-es/lodash.js:10
    import * as lodash from './lodash.default.js';
    ^^^^^^

    SyntaxError: Cannot use import statement outside a module
''',
]
see_also = ["node-err-require-esm"]
+++

## What happened

A file with `import` statements was loaded as CommonJS. Node treats `.js` files as CommonJS unless the nearest `package.json` says otherwise. In Jest it usually means a dependency in `node_modules` ships ESM only and Jest didn't transform it.

## Fix

For your own Node code, tell Node the project is ESM. Add this to `package.json`:

```json
{
  "type": "module"
}
```

Or rename just that file to `.mjs`. After switching, `require`, `__dirname` and `module.exports` aren't available in those files; use `import`, `import.meta.dirname` and `export`.

If you'd rather stay on CommonJS, change the `import` lines to `require`:

```js
const express = require('express');
```

For TypeScript files, don't run them with plain `node` on older versions. Use `tsx`:

```sh
npx tsx src/index.ts
```

For Jest with an ESM-only package, let Babel or ts-jest transform it by excluding it from the ignore list in `jest.config.js`:

```js
transformIgnorePatterns: ['/node_modules/(?!(lodash-es)/)'],
```

Replace `lodash-es` with the package named in the error. Switching to Vitest is another option, since it handles ESM natively.

## Why

Node has two module systems. `import` is only valid in ES modules, so when a file is parsed as CommonJS the parser stops at the first `import` keyword. Recent Node versions detect ESM syntax automatically in some cases, but Jest and many loaders still don't.
