+++
id = "python-relative-import-no-parent"
title = "ImportError: attempted relative import with no known parent package"
tools = ["python", "python3"]
match = [
  'ImportError: attempted relative import with no known parent package',
  'ImportError: attempted relative import beyond top-level package',
]
examples = [
  '''
Traceback (most recent call last):
  File "/home/me/project/app/main.py", line 1, in <module>
    from .utils import helper
ImportError: attempted relative import with no known parent package
''',
  'ImportError: attempted relative import beyond top-level package',
]
see_also = ["python-module-not-found"]
+++

## What happened

You ran a file inside a package directly, like `python app/main.py`, and that file uses a relative import such as `from .utils import helper`. Run that way, Python treats the file as a standalone script with no package, so the `.` has nothing to be relative to.

## Fix

Run it as a module from the project root (the folder that contains `app/`). Use dots, not slashes, and leave off `.py`:

```sh
cd /path/to/project
python -m app.main
```

Make sure `app/` has an `__init__.py` if you're on an older setup or tools complain.

In VS Code, set `"module": "app.main"` instead of `"program"` in your `launch.json` debug config.

If the file is meant to be a script you run directly, switch to an absolute import instead: `from app.utils import helper`, and still run from the project root (or install the project with `pip install -e .`).

"beyond top-level package" is the same problem one level up: the `..` reaches past the package Python knows about. Run from a higher folder with `-m`, or use absolute imports.

## Why

Relative imports resolve against `__package__`. When you run `python file.py`, that file becomes `__main__` with no package set. `python -m pkg.mod` imports it as part of `pkg`, so the relative import works.
