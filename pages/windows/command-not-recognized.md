+++
id = "windows-command-not-recognized"
title = "'X' is not recognized as an internal or external command"
tools = ["cmd", "powershell", "pwsh"]
platforms = ["windows"]
match = [
  '(?P<command>[^\x27\s]+)\x27 is not recognized as an internal or external',
  'The term \x27(?P<command>[^\x27]+)\x27 is not recognized as (?:the|a) name of a',
]
examples = [
  '''
'node' is not recognized as an internal or external command,
operable program or batch file.
''',
  '''docker : The term 'docker' is not recognized as the name of a cmdlet, function, script file, or operable program. Check the spelling of the name, or if a path was included, verify that the path is correct and try again.''',
  '''git: The term 'git' is not recognized as a name of a cmdlet, function, script file, or executable program.''',
]
see_also = ["linux-command-not-found"]
+++

## What happened

Windows looked for `{command}` in every folder on your `PATH` and didn't find it. Either the program isn't installed, or it is but its folder was never added to `PATH`. Very often you just installed it and are still using a terminal that was opened before the install.

## Fix

First, close every terminal (and VS Code, if you use its terminal) and open a new one. Installers change `PATH`, but already open windows keep the old value.

Check whether Windows can find it now:

```powershell
Get-Command {command}
where.exe {command}
```

If it's not installed, install it. With winget, for example:

```powershell
winget search {command}
winget install <Id from the search>
```

If it's installed but not found, add its folder to your user `PATH`: Start > "Edit environment variables for your account" > `Path` > Edit > New, paste the folder (for example `C:\Program Files\nodejs\`), click OK, and open a new terminal.

For `python`: if typing `python` opens the Microsoft Store or does nothing, turn off the store aliases in Settings > Apps > Advanced app settings > App execution aliases. Or use the launcher, `py`, which the python.org installer adds.

Running a script or exe in the current folder from PowerShell needs `.\` in front, for example `.\build.bat`. PowerShell doesn't search the current folder on its own.

## Why

cmd and PowerShell only run programs from the folders listed in `PATH` (plus the current folder, for cmd). If none of them contains `{command}.exe`, `.cmd` or `.bat`, you get this error.
