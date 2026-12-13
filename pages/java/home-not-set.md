+++
id = "java-home-not-set"
title = "JAVA_HOME is not set / set to an invalid directory"
tools = ["gradle", "gradlew", "maven", "mvn"]
match = [
  '''JAVA_HOME is not set and no 'java' command could be found in your PATH''',
  'JAVA_HOME is set to an invalid directory: (?P<dir>.+)',
  'The JAVA_HOME environment variable is not defined correctly',
]
examples = [
  '''
ERROR: JAVA_HOME is not set and no 'java' command could be found in your PATH.

Please set the JAVA_HOME variable in your environment to match the
location of your Java installation.
''',
  '''
ERROR: JAVA_HOME is set to an invalid directory: C:\Program Files\Java\jdk-17\bin

Please set the JAVA_HOME variable in your environment to match the
location of your Java installation.
''',
  '''
The JAVA_HOME environment variable is not defined correctly,
this environment variable is needed to run this program.
''',
]
+++

## What happened

`gradlew` or `mvn` can't find a Java installation. Either no JDK is installed, or `JAVA_HOME` points somewhere wrong. A common mistake is pointing it at the JDK's `bin` folder instead of the JDK folder itself, or at a JDK that was uninstalled or upgraded.

## Fix

Check whether a JDK is installed at all:

```sh
java -version
```

If not, install one:

```powershell
# Windows
winget install EclipseAdoptium.Temurin.21.JDK
```

```sh
# macOS
brew install --cask temurin@21

# Debian / Ubuntu
sudo apt install openjdk-21-jdk
```

Set `JAVA_HOME` to the JDK folder, the one that contains `bin`, not `bin` itself.

macOS / Linux, in `~/.zshrc` or `~/.bashrc`:

```sh
# macOS
export JAVA_HOME="$(/usr/libexec/java_home -v 21)"

# Linux
export JAVA_HOME="$(dirname "$(dirname "$(readlink -f "$(which javac)")")")"
```

Windows (PowerShell; use your real JDK path):

```powershell
[Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Eclipse Adoptium\jdk-21.0.5.11-hotspot", "User")
```

Make sure `%JAVA_HOME%\bin` is on your PATH too. Then open a new terminal and run `./gradlew --version` or `mvn -v` to check.

## Why

The Gradle wrapper and Maven scripts look for `java` in `$JAVA_HOME/bin` first, then on your PATH. They don't search the disk for a JDK, and environment changes only reach terminals opened after the change.
