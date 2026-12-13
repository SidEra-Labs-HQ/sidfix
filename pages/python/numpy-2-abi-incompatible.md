+++
id = "python-numpy-2-abi-incompatible"
title = "A module that was compiled using NumPy 1.x cannot be run in NumPy 2.x"
tools = ["python", "pip", "numpy"]
match = [
  'A module that was compiled using NumPy 1\.x cannot be run in\s+NumPy (?P<numpy_version>[\d.]+)',
  'numpy\.dtype size changed, may indicate binary incompatibility',
]
examples = [
  '''
A module that was compiled using NumPy 1.x cannot be run in
NumPy 2.0.0 as it may crash. To support both 1.x and 2.x
versions of NumPy, modules must be compiled with NumPy 2.0.
Some module may need to rebuild instead e.g. with 'pybind11>=2.12'.

If you are a user of the module, the easiest solution will be to
downgrade to 'numpy<2' or try to upgrade the affected module.
We expect that some modules will need time to support NumPy 2.
''',
  'ValueError: numpy.dtype size changed, may indicate binary incompatibility. Expected 96 from C header, got 88 from PyObject',
]
+++

## What happened

NumPy {numpy_version} got installed (often pulled in as an upgrade by some other package), but another package in the same environment was compiled against NumPy 1.x. Its compiled code doesn't work with the new NumPy, so the import stops. The traceback under the message shows which package it is, often pandas, scipy, opencv, torch or matplotlib on an older version.

The `numpy.dtype size changed` variant is the same mismatch: a compiled package and the installed NumPy were built for different versions.

## Fix

Best fix: upgrade the package named in the traceback to a release built for NumPy 2:

```sh
python -m pip install --upgrade <package>
```

If that package has no NumPy 2 build yet, pin NumPy below 2 for now:

```sh
python -m pip install "numpy<2"
```

Then add the pin to your `requirements.txt` or `pyproject.toml` so the next install doesn't undo it.

If several packages are stuck, a fresh venv often sorts it out faster than patching the old one, because the resolver picks versions that fit together:

```sh
python -m venv .venv-new
source .venv-new/bin/activate     # Windows: .\.venv-new\Scripts\Activate.ps1
pip install -r requirements.txt
```

## Why

NumPy 2.0 changed its C ABI. Extensions compiled against NumPy 1.x read NumPy's internal structures with the old layout, which could crash, so NumPy refuses to load them. Extensions built against NumPy 2 work with both 1.x and 2.x.
