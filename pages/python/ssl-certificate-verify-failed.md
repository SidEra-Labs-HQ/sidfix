+++
id = "python-ssl-certificate-verify-failed"
title = "SSL: CERTIFICATE_VERIFY_FAILED"
tools = ["python", "pip", "requests", "urllib"]
match = [
  '''\[SSL: CERTIFICATE_VERIFY_FAILED\] certificate verify failed: (?P<reason>[^(']+?) \(_ssl''',
  '\[SSL: CERTIFICATE_VERIFY_FAILED\]',
]
examples = [
  "ssl.SSLCertVerificationError: [SSL: CERTIFICATE_VERIFY_FAILED] certificate verify failed: unable to get local issuer certificate (_ssl.c:1006)",
  "urllib.error.URLError: <urlopen error [SSL: CERTIFICATE_VERIFY_FAILED] certificate verify failed: unable to get local issuer certificate (_ssl.c:1000)>",
  "WARNING: Retrying (Retry(total=4, connect=None, read=None, redirect=None, status=None)) after connection broken by 'SSLError(SSLCertVerificationError(1, '[SSL: CERTIFICATE_VERIFY_FAILED] certificate verify failed: self-signed certificate in certificate chain (_ssl.c:1006)'))': /simple/requests/",
]
+++

## What happened

Python opened an HTTPS connection but couldn't verify the server's certificate ({reason}). Two causes cover most cases: Python has no CA certificates to check against (common with the python.org installer on macOS), or a corporate proxy or antivirus is intercepting HTTPS with its own certificate.

## Fix

**macOS, python.org installer:** run the certificate script that ships with it (adjust the version):

```sh
open "/Applications/Python 3.13/Install Certificates.command"
```

**Behind a company proxy or antivirus ("self-signed certificate in certificate chain"):** make Python trust your OS certificate store, where IT already installed their root certificate.

```sh
python -m pip install --upgrade pip      # recent pip uses the OS store via truststore
python -m pip install truststore
```

Then, for your own code, call this once at startup:

```python
import truststore
truststore.inject_into_ssl()
```

Or point tools at the company CA file (ask IT for the `.pem`):

```sh
pip config set global.cert /path/to/company-ca.pem
export REQUESTS_CA_BUNDLE=/path/to/company-ca.pem   # requests
export SSL_CERT_FILE=/path/to/company-ca.pem        # ssl / urllib
```

```powershell
pip config set global.cert C:\path\to\company-ca.pem
$env:REQUESTS_CA_BUNDLE = "C:\path\to\company-ca.pem"
```

**Linux:** make sure the CA bundle is installed: `sudo apt install ca-certificates` (or your distro's equivalent).

Turning verification off (`verify=False`, `--trusted-host`, `ssl._create_unverified_context`) hides the error but lets anyone on the network read or change your traffic, including the packages you install. Use it only for a one-off test.

## Why

Python checks the server's certificate chain against a list of trusted root CAs. If that list is missing, or the chain ends at a root it doesn't know (like a proxy's private CA), the handshake fails.
