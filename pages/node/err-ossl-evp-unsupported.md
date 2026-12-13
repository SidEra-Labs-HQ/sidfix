+++
id = "node-err-ossl-evp-unsupported"
title = "digital envelope routines::unsupported (ERR_OSSL_EVP_UNSUPPORTED)"
tools = ["node", "webpack", "react-scripts", "vue-cli"]
match = [
  'error:0308010C:digital envelope routines::unsupported',
  'ERR_OSSL_EVP_UNSUPPORTED',
]
examples = [
  '''
Error: error:0308010C:digital envelope routines::unsupported
    at new Hash (node:internal/crypto/hash:69:19)
    at Object.createHash (node:crypto:133:10)
    at module.exports (/home/sam/app/node_modules/webpack/lib/util/createHash.js:135:53)
    at NormalModule._initBuildHash (/home/sam/app/node_modules/webpack/lib/NormalModule.js:417:16) {
  opensslErrorStack: [ 'error:03000086:digital envelope routines::initialization error' ],
  library: 'digital envelope routines',
  reason: 'unsupported',
  code: 'ERR_OSSL_EVP_UNSUPPORTED'
}
''',
]
+++

## What happened

An old build tool, almost always webpack 4 (used by `react-scripts` 4, Vue CLI 4, older Next.js and Angular), asked Node for the MD4 hash. Node 17 and later ship OpenSSL 3, which disables MD4 by default, so the build crashes. You probably upgraded Node and ran `npm start` or `npm run build` on an older project.

## Fix

The real fix is to upgrade the tool that uses MD4:

```sh
npm install webpack@latest            # if you use webpack directly (5.61 or later is fine)
npm install react-scripts@latest      # Create React App projects
```

For Vue CLI projects, upgrade `@vue/cli-service` to v5. For Next.js, upgrade to 12 or later.

If you can't upgrade right now, re-enable the legacy OpenSSL algorithms for this one run:

```sh
NODE_OPTIONS=--openssl-legacy-provider npm start     # macOS / Linux
```

```powershell
$env:NODE_OPTIONS="--openssl-legacy-provider"; npm start   # Windows
```

This turns old, weak algorithms back on for the whole Node process. It's fine as a stopgap for a local build, but plan the upgrade. Don't bake it into production scripts and forget about it.

## Why

webpack 4 hashes modules with MD4. OpenSSL 3 moved MD4 into the "legacy" provider, which Node doesn't load by default, so `crypto.createHash('md4')` fails with `ERR_OSSL_EVP_UNSUPPORTED`.
