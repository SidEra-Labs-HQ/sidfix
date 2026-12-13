+++
id = "java-unsupported-class-version"
title = "UnsupportedClassVersionError (compiled by a more recent Java)"
tools = ["java", "maven", "gradle"]
match = [
  'UnsupportedClassVersionError: (?P<class>\S+) has been compiled by a more recent version of the Java Runtime \(class file version (?P<have>\d+)\.\d+\), this version of the Java Runtime only recognizes class file versions up to (?P<max>\d+)\.\d+',
  'UnsupportedClassVersionError: (?P<class>\S+) : Unsupported major\.minor version (?P<have>\d+)\.\d+',
]
examples = [
  '''
Error: LinkageError occurred while loading main class com.example.App
	java.lang.UnsupportedClassVersionError: com/example/App has been compiled by a more recent version of the Java Runtime (class file version 65.0), this version of the Java Runtime only recognizes class file versions up to 61.0
''',
  '''Exception in thread "main" java.lang.UnsupportedClassVersionError: org/springframework/boot/loader/launch/JarLauncher has been compiled by a more recent version of the Java Runtime (class file version 61.0), this version of the Java Runtime only recognizes class file versions up to 55.0''',
  '''Exception in thread "main" java.lang.UnsupportedClassVersionError: com/example/App : Unsupported major.minor version 52.0''',
]
see_also = ["java-gradle-unsupported-class-file-version", "java-home-not-set"]
+++

## What happened

`{class}` was compiled for a newer Java than the one running it. The class file is version {have}, and your `java` only understands up to {max}. Usually you have two JDKs installed and the build used the new one while `java` on your PATH (or your server, IDE run config, or Docker image) is the old one.

| Class file version | Java |
|---|---|
| 52 | 8 |
| 55 | 11 |
| 61 | 17 |
| 65 | 21 |
| 66 | 22 |
| 67 | 23 |
| 68 | 24 |
| 69 | 25 |

## Fix

Check which Java is running it:

```sh
java -version
```

Run it with a Java at least as new as the one it was compiled for (class file {have} in the table above). Install one if needed, for example Java 21:

```powershell
# Windows
winget install EclipseAdoptium.Temurin.21.JDK
```

```sh
# macOS
brew install --cask temurin@21
```

Then point `JAVA_HOME` and your PATH at it, or pick it in your IDE's run configuration. For Docker, use a matching base image such as `eclipse-temurin:21-jre`.

If the app has to run on the older Java, compile for that version instead. Maven:

```xml
<properties>
  <maven.compiler.release>17</maven.compiler.release>
</properties>
```

Gradle:

```kotlin
java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(17)
    }
}
```

Plain `javac`: `javac --release 17 ...`. If the class comes from a library, you need an older version of that library or a newer Java.

## Why

Each Java release bumps the class file version, and a JVM refuses to load classes newer than itself because they may use bytecode or APIs it doesn't have. Older code always runs on newer Java, not the other way round.
