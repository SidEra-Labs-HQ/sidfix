+++
id = "python-windows-not-found"
title = "Python was not found / 'pip' is not recognized (Windows)"
tools = ["python", "pip", "powershell", "cmd"]
platforms = ["windows"]
match = [
  'Python was not found; run without arguments to install from the Microsoft Store',
  '''The term '(?P<cmd>pip3?|python3?)' is not recognized as (?:the|a) name of a cmdlet''',
  '''(?P<cmd>pip3?|python3?)' is not recognized as an internal or external command''',
]
examples = [
  'Python was not found; run without arguments to install from the Microsoft Store, or disable this shortcut from Settings > Manage App Execution Aliases.',
  '''
pip : The term 'pip' is not recognized as the name of a cmdlet, function, script file, or operable program. Check the
spelling of the name, or if a path was included, verify that the path is correct and try again.
At line:1 char:1
+ pip install requests
+ ~~~
    + CategoryInfo          : ObjectNotFound: (pip:String) [], CommandNotFoundException
    + FullyQualifiedErrorId : CommandNotFoundException
''',
  '''
'pip' is not recognized as an internal or external command,
operable program or batch file.
''',
]
+++

## What happened

Windows couldn't find a real `{cmd}` on your PATH. Either Python isn't installed, or it was installed without "Add python.exe to PATH". "Python was not found" comes from a stub `python.exe` that Windows ships, which only points you at the Microsoft Store.

## Fix

If you installed Python from python.org, use the `py` launcher. It's installed by default and doesn't need PATH:

```powershell
py --version
py -m pip install <package>
py -m venv .venv
```

Running pip as `py -m pip` (or `python -m pip`) is the safer habit anyway, because it always uses the matching Python.

To make `python` and `pip` work directly, rerun the python.org installer, choose "Modify", and tick "Add Python to environment variables". Or add these folders to your user PATH yourself (adjust the version):

```text
%LOCALAPPDATA%\Programs\Python\Python313\
%LOCALAPPDATA%\Programs\Python\Python313\Scripts\
```

If Python isn't installed at all, install it from python.org or with `winget install Python.Python.3.13`.

Still getting the Store message? Open Settings, search "Manage app execution aliases", and turn off "App Installer python.exe" and "python3.exe". Open a new terminal afterwards; old ones keep the old PATH.

## Why

Windows puts `%LOCALAPPDATA%\Microsoft\WindowsApps` on PATH with fake `python.exe` and `python3.exe` aliases. When no real Python comes earlier on PATH, those stubs run instead. `pip.exe` lives in Python's `Scripts` folder, so it's missing whenever that folder isn't on PATH.
