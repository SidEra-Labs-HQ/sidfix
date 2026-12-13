+++
id = "npm-eresolve"
title = "Peer dependency conflict (ERESOLVE unable to resolve dependency tree)"
tools = ["npm"]
match = [
  'ERESOLVE unable to resolve dependency tree',
  'ERESOLVE could not resolve',
]
examples = [
  '''
npm error code ERESOLVE
npm error ERESOLVE unable to resolve dependency tree
npm error
npm error While resolving: my-app@0.1.0
npm error Found: react@18.3.1
npm error node_modules/react
npm error   react@"^18.3.1" from the root project
npm error
npm error Could not resolve dependency:
npm error peer react@"^16.8.0 || ^17.0.0" from react-beautiful-dnd@13.1.1
''',
  '''
npm ERR! code ERESOLVE
npm ERR! ERESOLVE could not resolve
npm ERR!
npm ERR! While resolving: eslint-config-next@14.2.3
npm ERR! Found: eslint@9.3.0
''',
]
+++

## What happened

npm found two packages that disagree about which version of a shared dependency they need, and it refused to guess. This almost always shows up right after adding a package or upgrading a big one like React, ESLint or Angular. The lines under `Could not resolve dependency` name the package whose `peer` range doesn't accept the version you have.

## Fix

Read the `Found:` and `Could not resolve dependency:` lines. One package wants a version of a peer that you don't have.

The real fix is to line the versions up. Usually that means upgrading the package that's complaining to a release that supports your version:

```sh
npm view <package> peerDependencies
npm install <package>@latest
```

If no compatible release exists yet, you can install with the older, looser peer handling npm 6 used:

```sh
npm install --legacy-peer-deps
```

This skips the peer check. It usually works, but the package may misbehave at runtime with a peer version it was never tested against. If you go this way, keep it consistent so CI matches your machine:

```sh
npm config set legacy-peer-deps true --location=project
```

That writes it to the project's `.npmrc`. Commit that file.

Avoid `--force` unless you know why you need it. It accepts broken trees without telling you what it gave up.

## Why

Since npm 7, peer dependencies are installed automatically and checked strictly. When two packages ask for incompatible ranges of the same peer, there's no single tree that satisfies both, so npm stops with `ERESOLVE`.
