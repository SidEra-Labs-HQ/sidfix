+++
id = "python-module-not-found"
title = "ModuleNotFoundError: No module named"
tools = ["python", "python3", "pip"]
match = [
  '''ModuleNotFoundError: No module named '(?P<module>[\w.]+)'''',
]
examples = [
  '''
Traceback (most recent call last):
  File "/home/me/app/main.py", line 1, in <module>
    import requests
ModuleNotFoundError: No module named 'requests'
''',
  "ModuleNotFoundError: No module named 'yaml'",
]
see_also = ["python-relative-import-no-parent", "python-no-module-distutils", "python-missing-stdlib-module"]
+++

## What happened

Python can't find a module called `{module}`. Almost always the package is installed, just not into the Python that is running your code. Typical cases: you installed it outside the venv, your editor uses a different interpreter, or `pip` and `python` point at different installs.

## Fix

Install it with the exact Python you run, not a bare `pip`:

```sh
python -m pip install <package>
```

```powershell
# Windows
py -m pip install <package>
```

Check which interpreter is running and where it looks:

```sh
python -c "import sys; print(sys.executable)"
python -m pip show <package>
```

If you use a venv, activate it first (`source .venv/bin/activate`, or `.venv\Scripts\Activate.ps1` on Windows). In VS Code, pick the venv with "Python: Select Interpreter". In Jupyter, run `%pip install <package>` in a cell so it installs into the kernel's Python.

The import name is not always the package name. Some common ones:

| Import | Install |
|---|---|
| `cv2` | `opencv-python` |
| `yaml` | `pyyaml` |
| `PIL` | `pillow` |
| `sklearn` | `scikit-learn` |
| `bs4` | `beautifulsoup4` |
| `dotenv` | `python-dotenv` |

If `{module}` is your own code, run from the project root, or run it as a module: `python -m package.script`.

## Why

`import` searches the folders in `sys.path` of the running interpreter. Each Python install and each venv has its own `site-packages`, so a package installed in one is invisible to the others.
