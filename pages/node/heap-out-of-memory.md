+++
id = "node-heap-out-of-memory"
title = "JavaScript heap out of memory"
tools = ["node", "npm", "webpack", "next", "vite", "tsc", "jest"]
match = [
  'FATAL ERROR: .*JavaScript heap out of memory',
  'JavaScript heap out of memory',
]
examples = [
  '''
<--- Last few GCs --->

[48213:0x5f1c2a0]    61432 ms: Mark-Compact 2038.4 (2083.1) -> 2036.9 (2084.6) MB, 1688.21 / 0.00 ms  (average mu = 0.121, current mu = 0.014) allocation failure; scavenge might not succeed

<--- JS stacktrace --->

FATAL ERROR: Reached heap limit Allocation failed - JavaScript heap out of memory
''',
  'FATAL ERROR: Ineffective mark-compacts near heap limit Allocation failed - JavaScript heap out of memory',
]
+++

## What happened

Node used up the memory it allows itself for JavaScript objects and crashed. This mostly happens during big builds (webpack, Next.js, Angular, `tsc` on a large project) or test runs, and in CI or containers with little RAM. Sometimes it's a real memory leak in your own code, like a cache or array that only ever grows.

## Fix

Give Node a bigger heap. The value is in MB; 4096 is a good first try:

```sh
NODE_OPTIONS=--max-old-space-size=4096 npm run build   # macOS / Linux
```

```powershell
$env:NODE_OPTIONS="--max-old-space-size=4096"; npm run build   # Windows
```

To make it stick for a project, put it in the script in `package.json`. The `cross-env` package makes this work on every OS:

```json
"build": "cross-env NODE_OPTIONS=--max-old-space-size=4096 next build"
```

Don't set it higher than the RAM the machine or container really has, or the OS will kill the process instead.

If more memory only delays the crash, look for a leak. Run with `node --inspect` and take heap snapshots in Chrome DevTools (`chrome://inspect`) a minute apart, then compare what's growing.

For builds, also try: turning off source maps in production builds, upgrading the bundler, and in Jest running with `--maxWorkers=2` or `--runInBand` so fewer processes share the RAM.

## Why

V8 caps the old-generation heap (a few GB on 64-bit systems, less in some containers). When garbage collection can't free enough space under that cap, V8 aborts the process with this fatal error.
