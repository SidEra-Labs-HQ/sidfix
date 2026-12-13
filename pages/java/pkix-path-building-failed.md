+++
id = "java-pkix-path-building-failed"
title = "PKIX path building failed (unable to find valid certification path)"
tools = ["java", "maven", "mvn", "gradle", "gradlew"]
match = [
  'PKIX path building failed',
  'unable to find valid certification path to requested target',
]
examples = [
  '''
[ERROR] Failed to execute goal on project app: Could not resolve dependencies for project com.example:app:jar:1.0.0: Failed to collect dependencies at org.slf4j:slf4j-api:jar:2.0.13: Failed to read artifact descriptor for org.slf4j:slf4j-api:jar:2.0.13: The following artifacts could not be resolved: org.slf4j:slf4j-api:pom:2.0.13 (absent): Could not transfer artifact org.slf4j:slf4j-api:pom:2.0.13 from/to central (https://repo.maven.apache.org/maven2): PKIX path building failed: sun.security.provider.certpath.SunCertPathBuilderException: unable to find valid certification path to requested target -> [Help 1]
''',
  'javax.net.ssl.SSLHandshakeException: PKIX path building failed: sun.security.provider.certpath.SunCertPathBuilderException: unable to find valid certification path to requested target',
]
+++

## What happened

Java made an HTTPS connection (Maven or Gradle downloading dependencies, or your own code calling an API), and it didn't trust the server's certificate. On a work machine this is nearly always a corporate proxy or antivirus that inspects HTTPS and re-signs traffic with its own root certificate. Your browser trusts that root; Java's own trust store doesn't.

## Fix

On Windows and macOS, the quickest fix is to tell Java to use the operating system's trust store, which usually has the corporate root already.

```powershell
# Windows: Maven
$env:MAVEN_OPTS = "-Djavax.net.ssl.trustStoreType=Windows-ROOT"
```

```sh
# macOS: Maven
export MAVEN_OPTS="-Djavax.net.ssl.trustStoreType=KeychainStore"
```

For Gradle, put the same setting in `gradle.properties` as `systemProp.javax.net.ssl.trustStoreType=Windows-ROOT` (or `KeychainStore`).

Otherwise, import the root certificate into the JDK's trust store. Get the `.crt` file from your IT team, or export it from your browser (the top certificate in the chain), then:

```sh
keytool -importcert -cacerts -alias corp-root -file corp-root.crt -storepass changeit
```

Run it as administrator / with `sudo` if the JDK is in a system folder, and run it against the JDK that Maven or Gradle actually uses (`mvn -v` or `./gradlew --version` shows which). You need to repeat it after installing a new JDK.

If you're not behind a proxy, the server may be sending an incomplete certificate chain or using a self-signed certificate. Fix that on the server side, or import its CA as above.

Don't turn off certificate checks to get past this. It makes every download open to tampering.

## Why

Java ships its own list of trusted root certificates (`cacerts`) and by default ignores the OS one. If the certificate the server presents doesn't chain up to a root in that list, the TLS handshake fails with this error.
