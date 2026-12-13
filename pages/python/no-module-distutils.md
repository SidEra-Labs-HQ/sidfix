+++
id = "python-no-module-distutils"
title = "ModuleNotFoundError: No module named 'distutils' (Python 3.12+)"
tools = ["python", "pip", "setuptools"]
match = [
  '''ModuleNotFoundError: No module named 'distutils(?:\.(?P<submodule>\w+))?'''',
  '''No module named 'distutils\b''',
]
examples = [
  '''
Traceback (most recent call last):
  File "<string>", line 2, in <module>
  File "<pip-setuptools-caller>", line 34, in <module>
  File "/tmp/pip-install-3k1x/numpy_8c1f/setup.py", line 47, in <module>
    from distutils.core import setup
ModuleNotFoundError: No module named 'distutils'
''',
  "ModuleNotFoundError: No module named 'distutils.msvccompiler'",
]
see_also = ["python-module-not-found", "python-failed-building-wheel"]
+++

## What happened

You're on Python 3.12 or newer, and something tried to `import distutils`. `distutils` was removed from the standard library in 3.12. Usually it's an old version of a package (or an old pip, virtualenv or setup.py) that hasn't caught up.

## Fix

Most often you're installing an old pinned version that predates 3.12, like `numpy<1.26`. Upgrade the package to a release that supports your Python:

```sh
python -m pip install --upgrade pip setuptools
python -m pip install --upgrade <package>
```

If it's your own code or a library you can't upgrade, installing setuptools brings back a compatible `distutils`. setuptools provides it for any code that imports it after setuptools is installed:

```sh
python -m pip install setuptools
```

On Debian/Ubuntu with the system Python, do this inside a venv. For Python 3.11 and older on those systems, the missing piece is the `python3-distutils` package instead (`sudo apt install python3-distutils`).

If pip itself crashes with this error in a new venv, the venv got an old pip. Refresh it:

```sh
python -m ensurepip --upgrade
python -m pip install --upgrade pip
```

If nothing supports 3.12+ yet, use Python 3.11 for that project, for example `uv venv --python 3.11`.

## Why

PEP 632 deprecated `distutils` in 3.10 and Python 3.12 removed it. setuptools ships its own copy and exposes it under the `distutils` name, which is why installing setuptools usually fixes old code.
