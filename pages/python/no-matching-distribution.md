+++
id = "python-no-matching-distribution"
title = "Could not find a version that satisfies the requirement / No matching distribution found"
tools = ["pip", "python"]
match = [
  'Could not find a version that satisfies the requirement (?P<package>[^\s(]+)',
  'No matching distribution found for (?P<package>\S+)',
]
examples = [
  '''
ERROR: Could not find a version that satisfies the requirement tensorflow (from versions: none)
ERROR: No matching distribution found for tensorflow
''',
  '''
ERROR: Could not find a version that satisfies the requirement numpy==1.21.0 (from versions: 1.26.0, 1.26.1, 1.26.2, 1.26.3, 1.26.4, 2.0.0, 2.0.1, 2.0.2, 2.1.0)
ERROR: No matching distribution found for numpy==1.21.0
''',
]
see_also = ["python-ssl-certificate-verify-failed", "python-failed-building-wheel"]
+++

## What happened

pip looked for `{package}` and found nothing it is allowed to install. Read the `(from versions: ...)` part. `none` means pip found no files at all for your setup. A list of versions means the package exists, but not in the version you pinned.

## Fix

**`(from versions: none)`**, most likely causes first:

1. Your Python is too new or too old for the package. Big packages like tensorflow and torch often lag new Python releases by months. Check the supported versions on pypi.org, then make a venv with one of them:

   ```sh
   python --version
   uv venv --python 3.12        # or: py -3.12 -m venv .venv on Windows
   ```

2. The name is wrong. The pip name often differs from the import name: `opencv-python` not `cv2`, `pyyaml` not `yaml`, `scikit-learn` not `sklearn`, `pillow` not `PIL`. Check with a search on pypi.org.
3. You're on 32-bit Python, or an unusual platform (ARM Linux, Alpine). Run `python -c "import platform; print(platform.architecture(), platform.machine())"`. On Windows, install 64-bit Python.
4. pip can't reach PyPI (offline, proxy, certificate problem). Run with `-v` and look for connection or SSL errors above the message.

**Version list shown, but not yours:** the version you pinned doesn't exist or doesn't support your Python. Pick one from the list, loosen the pin (`numpy>=1.26`), or use the older Python that version needs.

## Why

pip only considers files whose tags match your interpreter (Python version, ABI, OS, CPU). If a package has no matching wheel and no source archive, or the pin excludes everything that matches, pip has nothing to install.
