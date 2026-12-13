+++
id = "rust-link-exe-not-found"
title = "linker `link.exe` not found (MSVC build tools missing)"
tools = ["cargo", "rustc", "rustup"]
platforms = ["windows"]
match = [
  'error: linker `link\.exe` not found',
  'the msvc targets depend on the msvc linker but `link\.exe` was not found',
]
examples = [
  '''
error: linker `link.exe` not found
  |
  = note: program not found

note: the msvc targets depend on the msvc linker but `link.exe` was not found

note: please ensure that Visual Studio 2017 or later, or Build Tools for Visual Studio were installed with the Visual C++ option.

note: VS Code is a different product, and is not sufficient.

error: could not compile `hello` (bin "hello") due to 1 previous error
''',
]
see_also = ["rust-linker-cc-not-found"]
+++

## What happened

You installed Rust on Windows and ran `cargo build` or `cargo run` for the first time. Rust compiled your code fine but couldn't link it, because the Microsoft C++ linker isn't installed. VS Code doesn't include it.

## Fix

Install the Visual Studio Build Tools with the C++ workload:

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Or run the Visual Studio Installer by hand and tick **Desktop development with C++**. Make sure **MSVC v143 build tools** and a **Windows 11 SDK** (or Windows 10 SDK) are checked on the right.

Then close and reopen your terminal so it picks up the new tools, and build again.

If Build Tools are already installed, open the Visual Studio Installer, click **Modify** and check that the C++ workload is really there. Installing Visual Studio without it is the usual mistake.

If you can't install Build Tools at all, you can use the GNU toolchain instead. It links with the MinGW tools that ship with it:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
```

Some crates with C dependencies are harder to build this way, so prefer MSVC if you can.

## Why

The default Rust target on Windows is `x86_64-pc-windows-msvc`, which uses Microsoft's `link.exe` and the Windows SDK libraries. rustup installs the compiler, but not the linker or the SDK.
