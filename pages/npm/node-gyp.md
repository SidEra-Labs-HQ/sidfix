+++
id = "npm-node-gyp"
title = "Native module build fails (node-gyp: Python or compiler missing)"
tools = ["npm", "node-gyp", "yarn", "pnpm"]
match = [
  'gyp ERR! find Python',
  'gyp ERR! find VS',
  'gyp ERR! stack Error: Could not find any Visual Studio installation to use',
  'gyp ERR! stack Error: not found: make',
  'gyp ERR! build error',
  'gyp ERR! configure error',
]
examples = [
  '''
npm error gyp ERR! find Python
npm error gyp ERR! find Python Python is not set from command line or npm configuration
npm error gyp ERR! find Python Python is not set from environment variable PYTHON
npm error gyp ERR! find Python checking if "python3" can be used
npm error gyp ERR! find Python - "python3" is not in PATH or produced an error
''',
  '''
npm ERR! gyp ERR! find VS could not find a version of Visual Studio 2017 or newer to use
npm ERR! gyp ERR! stack Error: Could not find any Visual Studio installation to use
''',
  '''
npm ERR! gyp ERR! build error
npm ERR! gyp ERR! stack Error: not found: make
''',
  '''
gyp ERR! configure error
gyp ERR! stack Error: `gyp` failed with exit code: 1
''',
]
+++

## What happened

A package you installed (or one of its dependencies) has native C/C++ code, and npm tried to compile it with node-gyp. The build needs Python plus a C++ toolchain, and one of them is missing. Common culprits are `bcrypt`, `sqlite3`, `canvas`, `node-sass` and older `sharp`.

## Fix

First check whether you even need to build. Often a newer version of the package ships prebuilt binaries for your Node version:

```sh
npm ls <package>
npm install <package>@latest
```

If you're on a brand-new Node release, the package may not have prebuilds for it yet. Switching to the current LTS often fixes it with no compiler at all.

Otherwise, install the build tools.

macOS:

```sh
xcode-select --install
```

Debian / Ubuntu:

```sh
sudo apt install python3 make g++
```

Fedora:

```sh
sudo dnf install python3 make gcc-c++
```

Windows: install Python 3 and Visual Studio Build Tools with the "Desktop development with C++" workload:

```powershell
winget install Python.Python.3.12
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Open a new terminal afterwards so PATH is updated, then reinstall:

```sh
npm install
```

If Python is installed but not found, tell npm where it is:

```sh
npm config set python /usr/bin/python3
```

If the error mentions `No module named 'distutils'`, your node-gyp is too old for Python 3.12. Update npm (`npm install -g npm@latest`), which bundles a newer node-gyp.

## Why

Native addons are compiled on your machine at install time unless the package provides a prebuilt binary. node-gyp drives that build and needs Python to generate the project files and a C++ compiler (`make`/`g++`, Xcode, or MSVC) to build it.
