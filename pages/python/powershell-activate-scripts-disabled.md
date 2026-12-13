+++
id = "python-powershell-activate-scripts-disabled"
title = "venv Activate.ps1 cannot be loaded because running scripts is disabled"
tools = ["powershell", "python", "venv", "virtualenv"]
platforms = ["windows"]
match = [
  'Activate\.ps1\s+cannot\s+be\s+loaded\s+because\s+running\s+scripts\s+is\s+disabled\s+on\s+this\s+system',
]
examples = [
  '''
.\.venv\Scripts\activate : File C:\Users\me\project\.venv\Scripts\Activate.ps1 cannot be loaded because running scripts is
disabled on this system. For more information, see about_Execution_Policies at https:/go.microsoft.com/fwlink/?LinkID=135170.
At line:1 char:1
+ .\.venv\Scripts\activate
+ ~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : SecurityError: (:) [], PSSecurityException
    + FullyQualifiedErrorId : UnauthorizedAccess
''',
  '''venv\Scripts\Activate.ps1 cannot be loaded because running scripts is disabled on this system. For more information, see about_Execution_Policies at https:/go.microsoft.com/fwlink/?LinkID=135170.''',
]
+++

## What happened

You tried to activate a virtual environment in PowerShell. Activation runs a PowerShell script, `Activate.ps1`, and Windows' default execution policy blocks all local scripts.

## Fix

Allow scripts for just this terminal window. Nothing changes permanently:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\.venv\Scripts\Activate.ps1
```

To fix it for good for your user account, use `RemoteSigned`. Your own local scripts run; scripts downloaded from the internet still need a signature. This is the policy Microsoft recommends for developer machines and it doesn't need admin:

```powershell
Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned
```

Don't want to change the policy at all? Skip activation and call the venv's Python directly, or activate from `cmd`:

```powershell
.\.venv\Scripts\python.exe -m pip install <package>
.\.venv\Scripts\python.exe main.py
```

```bat
.venv\Scripts\activate.bat
```

If your company manages the policy, `Set-ExecutionPolicy` will fail or be overridden. Use the direct `python.exe` route then.

## Why

PowerShell's execution policy defaults to `Restricted` on Windows client editions, which blocks every `.ps1` file. A venv's activation script is a `.ps1`, so it's blocked like any other.
