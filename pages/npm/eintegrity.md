+++
id = "npm-eintegrity"
title = "Package checksum mismatch (EINTEGRITY)"
tools = ["npm"]
match = [
  'integrity checksum failed when using sha\d+: wanted',
  'code EINTEGRITY',
]
examples = [
  '''
npm error code EINTEGRITY
npm error sha512-Wd8Kq9T9Lp1x2m4cS7bQkV0aYw== integrity checksum failed when using sha512: wanted sha512-Wd8Kq9T9Lp1x2m4cS7bQkV0aYw== but got sha512-3pT1nGq2Rk8fM0vXlZ4cAe==. (52817 bytes)
''',
  '''
npm ERR! code EINTEGRITY
npm ERR! Verification failed while extracting lodash@4.17.21:
''',
]
+++

## What happened

npm downloaded a package, hashed it, and the result didn't match the hash recorded in `package-lock.json` or in npm's cache. npm won't install a file it can't verify. The usual causes are a corrupted cache entry, a download mangled by a proxy, or a lock file written against a different registry or mirror.

## Fix

Check and repair the cache first. This is the most common cause:

```sh
npm cache verify
npm install
```

If it still fails, clear the cache completely and try again:

```sh
npm cache clean --force
npm install
```

If the lock file was created against another registry (a company mirror, Artifactory, a different npm registry), the stored hashes may not match what your registry serves. Check which registry you're using:

```sh
npm config get registry
```

Once you're sure the registry is the right one, regenerate the lock file:

```sh
rm -rf node_modules package-lock.json   # macOS / Linux
npm install
```

```powershell
Remove-Item -Recurse -Force node_modules, package-lock.json   # Windows
npm install
```

Don't hand-edit or strip the `integrity` fields from the lock file. They are what protects you from a tampered package.

## Why

Every entry in `package-lock.json` stores a Subresource Integrity hash of the tarball. npm checks each download against it, and a mismatch means the bytes it got are not the bytes the lock file expects.
