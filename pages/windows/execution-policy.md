+++
id = "windows-execution-policy"
title = "Running scripts is disabled on this system (PowerShell execution policy)"
tools = ["powershell", "pwsh", "npm", "npx", "yarn", "pnpm"]
platforms = ["windows"]
match = [
  'File (?P<file>.+?\.ps1) cannot be loaded because running scripts is disabled on this system',
  'cannot be loaded because running scripts is disabled on this system',
]
examples = [
  'File C:\Users\dev\scripts\backup.ps1 cannot be loaded because running scripts is disabled on this system. For more information, see about_Execution_Policies at https:/go.microsoft.com/fwlink/?LinkID=135170.',
  '''npm : File C:\Program Files\nodejs\npm.ps1 cannot be loaded because running scripts is disabled on this system. For more information, see
about_Execution_Policies at https:/go.microsoft.com/fwlink/?LinkID=135170.
At line:1 char:1
+ npm install
+ ~~~
    + CategoryInfo          : SecurityError: (:) [], PSSecurityException
    + FullyQualifiedErrorId : UnauthorizedAccess''',
]
+++

## What happened

PowerShell refused to run `{file}` because the execution policy on this machine blocks scripts. The default on Windows client editions is `Restricted`, which allows no `.ps1` files at all. You usually hit this activating a Python venv, or running `npm`, `npx` or `yarn`, which install a `.ps1` shim.

## Fix

Allow local scripts for your user only. No admin rights needed:

```powershell
Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned
```

Then open a new PowerShell window and run the command again. `RemoteSigned` runs scripts you wrote or installed locally, but still blocks unsigned scripts downloaded from the internet unless you unblock them with `Unblock-File`.

If you can't or don't want to change the policy:

- For npm, call the `.cmd` shim instead: `npm.cmd install`, `npx.cmd ...`.
- For a single session only: `Set-ExecutionPolicy -Scope Process -ExecutionPolicy RemoteSigned`.
- For a venv, use Command Prompt and run `venv\Scripts\activate.bat`.

If the change has no effect, `Get-ExecutionPolicy -List` shows which scope wins. A `MachinePolicy` or `UserPolicy` value is set by Group Policy, and only your IT admin can change it.

Avoid `Unrestricted` or `Bypass` for `LocalMachine`. They let any script run for every user, including ones that came from a download or an email attachment.

## Why

The execution policy is a safety setting that controls which PowerShell scripts may run. It's not a real security boundary, but it stops scripts from running by accident, and `Restricted` is the default on Windows desktops.
