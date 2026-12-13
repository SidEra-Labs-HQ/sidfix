+++
id = "python-user-installation-default"
title = "Defaulting to user installation because normal site-packages is not writeable"
tools = ["pip", "pip3"]
match = [
  'Defaulting to user installation because normal site-packages is not writeable',
]
examples = [
  '''
Defaulting to user installation because normal site-packages is not writeable
Collecting requests
  Using cached requests-2.32.3-py3-none-any.whl (64 kB)
''',
  '''
Defaulting to user installation because normal site-packages is not writeable
Requirement already satisfied: numpy in c:\users\me\appdata\roaming\python\python312\site-packages (2.1.0)
''',
]
see_also = ["python-externally-managed-environment", "python-module-not-found", "python-windows-not-found"]
+++

## What happened

You ran `pip install` outside a virtual environment, against a Python whose `site-packages` folder you can't write to (a system or "all users" install). pip didn't fail; it installed into your per-user folder instead. That's usually fine, but it explains a few things that come next: `No module named ...` from another Python, or `WARNING: The script ... is installed in '...' which is not on PATH`.

## Fix

The clean way is a virtual environment per project. Then pip always has a folder it can write to:

```sh
python -m venv .venv
source .venv/bin/activate        # macOS / Linux
pip install <package>
```

```powershell
py -m venv .venv
.\.venv\Scripts\Activate.ps1     # Windows
pip install <package>
```

For command-line tools, use `pipx install <tool>` or `uv tool install <tool>` instead of a user install.

If you do want the user install, make sure its scripts folder is on PATH so the commands it installed work:

```sh
python -m site --user-base       # add <that>/bin to PATH on macOS / Linux
```

```powershell
py -m site --user-site           # the Scripts folder sits next to this site-packages folder
```

Don't run `sudo pip install` to force the system location. It mixes pip files with the ones your OS package manager owns and can break system tools.

## Why

pip checks whether it can write to the interpreter's `site-packages`. If not, and no venv is active, it behaves as if you passed `--user` and installs into a per-user directory such as `~/.local/lib/python3.X/site-packages` or `%APPDATA%\Python\Python3X\site-packages`.
