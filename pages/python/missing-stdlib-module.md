+++
id = "python-missing-stdlib-module"
title = "No module named '_tkinter' / '_ctypes' / '_sqlite3' (Python built without it)"
tools = ["python", "python3", "pyenv"]
platforms = ["linux", "macos"]
match = [
  '''ModuleNotFoundError: No module named '(?P<module>_tkinter|tkinter|_ctypes|_sqlite3|_bz2|_lzma|_ssl|readline|_curses|_uuid)'''',
  '''No module named '(?:_tkinter|tkinter|_ctypes|_sqlite3|_bz2|_lzma|_ssl|readline|_curses|_uuid)'''',
]
examples = [
  '''
Traceback (most recent call last):
  File "/home/me/.pyenv/versions/3.12.4/lib/python3.12/tkinter/__init__.py", line 38, in <module>
    import _tkinter # If this fails your Python may not be configured for Tk
ModuleNotFoundError: No module named '_tkinter'
''',
  "ModuleNotFoundError: No module named 'tkinter'",
  "ModuleNotFoundError: No module named '_ctypes'",
  "ModuleNotFoundError: No module named '_sqlite3'",
]
see_also = ["python-module-not-found"]
+++

## What happened

`{module}` is part of Python's standard library, but your Python doesn't have it. You can't `pip install` it. Either your OS splits it into a separate package (tkinter on Debian, Ubuntu, Fedora and Homebrew), or your Python was compiled from source (pyenv, asdf, `./configure && make`) on a machine that was missing the library headers, so that module was skipped.

## Fix

**System or Homebrew Python, `tkinter` / `_tkinter`:** install the OS package.

```sh
sudo apt install python3-tk          # Debian / Ubuntu
sudo dnf install python3-tkinter     # Fedora
brew install python-tk@3.13          # Homebrew, match your Python version
```

**Python built by pyenv or asdf:** install the build dependencies, then rebuild that version.

```sh
# Debian / Ubuntu
sudo apt install build-essential libssl-dev zlib1g-dev libbz2-dev \
  libreadline-dev libsqlite3-dev libncursesw5-dev xz-utils tk-dev \
  libxml2-dev libxmlsec1-dev libffi-dev liblzma-dev uuid-dev

# macOS
brew install openssl readline sqlite3 xz zlib tcl-tk

pyenv install --force <version>
```

Recreate any venvs made from that Python afterwards; they still point at the old build.

Which header fixes which module: `_ctypes` needs libffi, `_tkinter` needs Tk, `_sqlite3` needs SQLite, `_bz2` needs bzip2, `_lzma` needs xz/liblzma, `_ssl` needs OpenSSL.

Don't want to compile at all? `uv python install` downloads prebuilt Pythons that include these modules.

## Why

These modules are thin wrappers around C libraries. Python's build skips any module whose library headers it can't find and only prints a warning at the end, so the gap shows up later as an import error.
