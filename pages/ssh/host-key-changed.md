+++
id = "ssh-host-key-changed"
title = "WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED"
tools = ["ssh", "git", "scp"]
match = [
  'WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!',
  'Host key for (?P<host>\S+) has changed and you have requested strict checking',
  'Offending \w+ key in (?P<file>.+?):(?P<line>\d+)\s',
]
examples = [
  '''
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
IT IS POSSIBLE THAT SOMEONE IS DOING SOMETHING NASTY!
Someone could be eavesdropping on you right now (man-in-the-middle attack)!
It is also possible that a host key has just been changed.
The fingerprint for the ED25519 key sent by the remote host is
SHA256:Xq3pVb0m1fT6r9KcY2eHnW8sLdJ4uA7zQ5gN1oP0iRk.
Please contact your system administrator.
Add correct host key in /home/dev/.ssh/known_hosts to get rid of this message.
Offending ED25519 key in /home/dev/.ssh/known_hosts:7
Host key for 192.168.1.50 has changed and you have requested strict checking.
Host key verification failed.
''',
]
see_also = ["ssh-host-key-verification-failed"]
+++

## What happened

The server at {host} presented a different host key than the one saved in your `known_hosts` the last time you connected. SSH refuses to connect because that's exactly what a man-in-the-middle attack looks like. The harmless and much more common causes: the server was reinstalled or rebuilt, a cloud VM or container got a new IP that used to belong to another machine, or the host rotated its keys.

## Fix

First make sure the change is expected. If it's your own server you just rebuilt, or the provider announced a key change, you're fine. If you can't explain it, don't connect: ask whoever runs the server for the new fingerprint and compare it to the one printed above.

Once you trust the new key, delete the old entry (line {line} of `{file}`):

```sh
ssh-keygen -R {host}
```

This works on Windows too. Then connect again and accept the new key after checking its fingerprint.

For GitHub, compare with the fingerprints published at https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/githubs-ssh-key-fingerprints before accepting.

Don't "fix" this with `StrictHostKeyChecking no` or by pointing `UserKnownHostsFile` at `/dev/null`. That turns off the only check that protects you from talking to the wrong server.

## Why

SSH remembers each server's public key on first connection. On later connections the server must prove it holds the matching private key. A different key means either a different machine or a re-keyed one, and SSH can't tell which.
