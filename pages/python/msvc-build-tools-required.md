+++
id = "python-msvc-build-tools-required"
title = "Microsoft Visual C++ 14.0 or greater is required"
tools = ["pip", "python", "setuptools"]
platforms = ["windows"]
match = [
  'Microsoft Visual C\+\+ 14\.0 (?:or greater )?is required',
]
examples = [
  '''
      running build_ext
      building 'Levenshtein' extension
      error: Microsoft Visual C++ 14.0 or greater is required. Get it with "Microsoft C++ Build Tools": https://visualstudio.microsoft.com/visual-cpp-build-tools/
      [end of output]
''',
  'error: Microsoft Visual C++ 14.0 is required. Get it with "Microsoft Visual C++ Build Tools": https://visualstudio.microsoft.com/downloads/',
]
see_also = ["python-failed-building-wheel"]
+++

## What happened

pip couldn't find a prebuilt wheel for a package, so it tried to compile its C or C++ code on your machine. Windows has no C compiler by default, so the build stopped.

## Fix

First try to avoid compiling at all. The usual reason there's no wheel is that your Python is newer than the package's last release. Upgrade pip and the package, then retry:

```powershell
py -m pip install --upgrade pip setuptools wheel
py -m pip install --upgrade <package>
```

If the package has no wheels for your Python yet, use a Python version it supports (check its page on pypi.org under "Download files"), for example in a venv made with `py -3.12 -m venv .venv`.

If you do need to compile, install the build tools:

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Or download "Build Tools for Visual Studio" from visualstudio.microsoft.com/visual-cpp-build-tools and tick "Desktop development with C++". Open a new terminal and run the install again.

## Why

Packages with C extensions ship compiled wheels per Python version and platform. When pip can't find a matching one it builds from the source archive, and on Windows that needs MSVC. "14.0" is the toolset family, so any current Visual Studio Build Tools satisfies it.
