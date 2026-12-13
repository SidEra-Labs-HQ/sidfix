+++
id = "java-gradle-unsupported-class-file-version"
title = "Gradle: Unsupported class file major version (Gradle too old for your JDK)"
tools = ["gradle", "gradlew", "android-studio"]
match = [
  'Unsupported class file major version (?P<major>\d+)',
  'configured to use incompatible Java (?P<java>\d+[\d.]*) and Gradle (?P<gradle>\d+[\d.]*)',
]
examples = [
  '''
FAILURE: Build failed with an exception.

* What went wrong:
Could not open cp_settings generic class cache for settings file '/home/sam/app/settings.gradle' (/home/sam/.gradle/caches/7.6/scripts/9x4f1l3n0gd3ka2yu0x8k1m2p).
> BUG! exception in phase 'semantic analysis' in source unit '_BuildScript_' Unsupported class file major version 65
''',
  '''
Your build is currently configured to use incompatible Java 21.0.3 and Gradle 8.2. Cannot sync the project.

We recommend upgrading to Gradle version 8.9.
''',
]
see_also = ["java-unsupported-class-version"]
+++

## What happened

Gradle is running on a JDK that is newer than it supports, so it can't read that JDK's class files. Find your Java version in the table below. This often happens right after installing a new JDK, or when Android Studio or IntelliJ switches its bundled JDK.

| Major version | Java | Minimum Gradle |
|---|---|---|
| 61 | 17 | 7.3 |
| 65 | 21 | 8.5 |
| 66 | 22 | 8.8 |
| 67 | 23 | 8.10 |
| 68 | 24 | 8.14 |
| 69 | 25 | 9.1 |

## Fix

Upgrade the Gradle wrapper. Edit `gradle/wrapper/gradle-wrapper.properties` and raise the version to one that supports your JDK (see the table above), for example:

```properties
distributionUrl=https\://services.gradle.org/distributions/gradle-8.14-bin.zip
```

Then run `./gradlew --version` (`gradlew.bat --version` on Windows) to check. On Android, you may also need a newer Android Gradle Plugin to go with the new Gradle.

Or keep the old Gradle and run it on an older JDK instead:

- Android Studio / IntelliJ: Settings > Build, Execution, Deployment > Build Tools > Gradle > **Gradle JDK**, pick a JDK 17.
- Command line: set `JAVA_HOME` to the older JDK, or add `org.gradle.java.home=/path/to/jdk-17` to `gradle.properties`.

If you're on Gradle 8.x and your code needs a newer Java than Gradle itself supports, use a toolchain. Gradle runs on one JDK and compiles with another:

```kotlin
java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(21)
    }
}
```

## Why

Gradle compiles your build scripts with Groovy and ASM, which have to understand the class format of the JDK Gradle runs on. Older Gradle releases ship versions of them that stop at an older class file version.
