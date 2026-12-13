+++
id = "node-err-require-esm"
title = "require() of an ES module (ERR_REQUIRE_ESM)"
tools = ["node", "ts-node", "jest"]
match = [
  '\[ERR_REQUIRE_ESM\]: require\(\) of ES Module (?P<path>.+?) from ',
  'ERR_REQUIRE_ESM',
]
examples = [
  '''
Error [ERR_REQUIRE_ESM]: require() of ES Module /home/sam/app/node_modules/node-fetch/src/index.js from /home/sam/app/index.js not supported.
Instead change the require of index.js in /home/sam/app/index.js to a dynamic import() which is available in all CommonJS modules.
    at Object.<anonymous> (/home/sam/app/index.js:1:15) {
  code: 'ERR_REQUIRE_ESM'
}
''',
]
see_also = ["node-cannot-use-import-statement"]
+++

## What happened

Your code uses `require()`, but the package or file at `{path}` is ESM-only. A lot of popular packages dropped CommonJS in a major release, for example `node-fetch` 3, `chalk` 5, `got` 12, `nanoid` 4 and `execa` 6. Upgrading one of them is the usual trigger.

## Fix

Pick one:

**Upgrade Node.** Node 20.19+ and 22.12+ can `require()` ES modules by default, as long as they don't use top-level `await`:

```sh
node --version
```

**Load it with a dynamic import.** This works in any CommonJS file:

```js
const { default: fetch } = await import('node-fetch');
```

Use it inside an `async` function if your file has no top-level `await`.

**Switch your project to ESM.** Add `"type": "module"` to `package.json` and change `require` to `import`:

```js
import fetch from 'node-fetch';
```

**Pin the last CommonJS version** if you can't change anything else, for example `npm install node-fetch@2` or `npm install chalk@4`. You'll stop getting updates, so treat this as temporary.

If this comes from TypeScript output, check `tsconfig.json`: `"module": "commonjs"` compiles your `import` statements into `require()` calls. Use `"module": "nodenext"` instead.

## Why

CommonJS loads modules synchronously, and ES modules can be asynchronous. Older Node versions refuse to `require()` an ES module at all and throw `ERR_REQUIRE_ESM`.
