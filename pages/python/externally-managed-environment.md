+++
id = "python-externally-managed-environment"
title = "pip refuses to install: externally-managed-environment (PEP 668)"
tools = ["pip", "pip3", "python", "python3"]
platforms = ["linux", "macos"]
match = [
  'error: externally-managed-environment',
  'This environment is externally managed',
]
examples = [
  '''
error: externally-managed-environment

× This environment is externally managed
╰─> To install Python packages system-wide, try apt install
    python3-xyz, where xyz is the package you are trying to
    install.

    If you wish to install a non-Debian-packaged Python package,
    create a virtual environment using python3 -m venv path/to/venv.
    Then use path/to/venv/bin/python and path/to/venv/bin/pip. Make
    sure you have python3-full installed.
''',
  '''
error: externally-managed-environment

× This environment is externally managed
╰─> To install Python packages system-wide, try brew install
    xyz, where xyz is the package you are trying to
    install.
''',
]
see_also = ["python-user-installation-default"]
+++

## What happened

You ran `pip install` against the Python that came with your OS (Debian, Ubuntu, Fedora) or with Homebrew. That Python is managed by the package manager, so pip now refuses to write into it. This is common on Ubuntu 23.04+, Debian 12+ and recent Homebrew.

## Fix

For a project, make a virtual environment and install into that:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install <package>
```

On Debian/Ubuntu you may need `sudo apt install python3-venv` (or `python3-full`) first.

For a command-line tool you want everywhere (black, httpie, yt-dlp), use pipx or uv. Each tool gets its own hidden venv:

```sh
pipx install <tool>
# or
uv tool install <tool>
```

If the package is a library your OS ships, the system package works too: `sudo apt install python3-<name>` or `brew install <name>`.

`pip install --break-system-packages` makes the error go away, but it can overwrite files the OS depends on and break system tools like apt helpers. Avoid it.

## Why

PEP 668 lets a distro mark its Python as "externally managed" with an `EXTERNALLY-MANAGED` file. pip sees it and stops, so pip and the system package manager don't fight over the same files.
