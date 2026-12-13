+++
id = "java-main-class-not-found"
title = "Could not find or load main class"
tools = ["java"]
match = [
  'Could not find or load main class (?P<class>\S+)',
]
examples = [
  '''
Error: Could not find or load main class Main
Caused by: java.lang.ClassNotFoundException: Main
''',
  '''
Error: Could not find or load main class Main.class
Caused by: java.lang.ClassNotFoundException: Main.class
''',
]
see_also = ["java-unsupported-class-version"]
+++

## What happened

`java` looked for a class called `{class}` on the classpath and didn't find it. Usually the name is wrong (it needs the full package name), you're in the wrong folder, or the classpath doesn't point at where the `.class` files are.

## Fix

Pass the class name, not the file name. No `.class` or `.java` on the end:

```sh
java Main          # not: java Main.class
```

If the file starts with a `package` line, use the full name and run from the folder above the package folders. For `package com.example;` in `src/com/example/Main.java`:

```sh
javac -d out src/com/example/Main.java
java -cp out com.example.Main
```

If you're using extra jars, list the output folder too. The separator is `:` on macOS/Linux and `;` on Windows:

```sh
java -cp "out:lib/*" com.example.Main          # macOS / Linux
```

```powershell
java -cp "out;lib/*" com.example.Main          # Windows
```

For a single file with no dependencies, Java 11+ can skip `javac`:

```sh
java Main.java
```

In an IDE, rebuild the project and check that the run configuration's main class matches the real package and class name.

## Why

The JVM finds classes by their fully qualified name under each classpath entry, so `com.example.Main` must be at `com/example/Main.class` inside one of them. The current folder is the default classpath only if you don't set `-cp` or `CLASSPATH`.
