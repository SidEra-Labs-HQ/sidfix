+++
id = "python-failed-building-wheel"
title = "Failed building wheel / Could not build wheels"
tools = ["pip", "python", "setuptools"]
match = [
  'Failed building wheel for (?P<package>[\w.\-]+)',
  'Could not build wheels for (?P<package>[\w.\-]+), which is required to install pyproject\.toml-based projects',
  'Failed to build installable wheels for some pyproject\.toml based projects \((?P<package>[^)]+)\)',
]
examples = [
  '''
  error: subprocess-exited-with-error

  × Building wheel for psycopg2 (pyproject.toml) did not run successfully.
  │ exit code: 1
  ╰─> [23 lines of output]
      Error: pg_config executable not found.
      [end of output]

  note: This error originates from a subprocess, and is likely not a problem with pip.
  ERROR: Failed building wheel for psycopg2
Failed to build psycopg2
ERROR: Could not build wheels for psycopg2, which is required to install pyproject.toml-based projects
''',
  'ERROR: Failed to build installable wheels for some pyproject.toml based projects (pyaudio)',
]
see_also = ["python-msvc-build-tools-required", "python-no-matching-distribution"]
+++

## What happened

pip had no ready-made wheel for `{package}` that fits your Python and OS, so it tried to build one from source, and the build failed. The last lines only say that it failed. The real reason is further up in the output.

## Fix

Scroll up to the first `error:` inside the build output. That line tells you what's missing.

Most often the cause is a Python version that's too new for the package. Check on pypi.org whether `{package}` has wheels for your version ("Download files" lists names like `cp313`). If not, upgrade the package, or use a Python version it supports:

```sh
python -m pip install --upgrade pip setuptools wheel
python -m pip install --upgrade {package}
```

```sh
# create a venv with an older Python (uv can download it for you)
uv venv --python 3.12
```

If the build error names a missing tool or header, install it and retry:

- `gcc` / `Python.h: No such file or directory`: `sudo apt install build-essential python3-dev`
- `pg_config executable not found` (psycopg2): install `psycopg2-binary` or `psycopg[binary]` instead, or `sudo apt install libpq-dev`
- `portaudio.h` (pyaudio): `sudo apt install portaudio19-dev` or `brew install portaudio`
- `Microsoft Visual C++ 14.0 or greater is required` (Windows): install the Visual Studio C++ Build Tools
- `can't find Rust compiler`: upgrade pip so it finds a wheel, or install Rust from rustup.rs

## Why

Packages with compiled parts publish wheels for specific Python versions and platforms. When none match, pip falls back to the source archive, which needs a compiler and the library headers the package links against.
