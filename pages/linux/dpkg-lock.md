+++
id = "linux-dpkg-lock"
title = "Could not get lock /var/lib/dpkg/lock-frontend"
tools = ["apt", "apt-get", "dpkg"]
platforms = ["linux"]
match = [
  'Could not get lock (?P<lockfile>/var/\S+?)\.?(?:\s|$)',
  'Unable to acquire the dpkg frontend lock',
  'Unable to lock (?:the administration|directory)',
]
examples = [
  '''E: Could not get lock /var/lib/dpkg/lock-frontend. It is held by process 2481 (unattended-upgr)
N: Be aware that removing the lock file is not a solution and may break your system.
E: Unable to acquire the dpkg frontend lock (/var/lib/dpkg/lock-frontend), is another process using it?''',
  'E: Could not get lock /var/lib/apt/lists/lock - open (11: Resource temporarily unavailable)',
]
+++

## What happened

Another package manager process is already running and holds `{lockfile}`. On a freshly booted Ubuntu machine it's nearly always `unattended-upgrades` installing security updates in the background. It can also be a second terminal running `apt`, or a GUI updater.

## Fix

Wait. Background updates usually finish within a few minutes. Newer apt prints the PID and name of the process holding the lock; you can also check:

```sh
ps aux | grep -E 'apt|dpkg|unattended' | grep -v grep
```

To wait for it in a script instead of failing:

```sh
sudo apt-get -o DPkg::Lock::Timeout=300 install -y <package>
```

If no apt or dpkg process is running at all (for example after a crash or a reboot mid-install), the lock is stale. The lock files are released when the process exits, so in that case apt should just work. If dpkg was interrupted, finish its work:

```sh
sudo dpkg --configure -a
sudo apt-get install -f
```

Don't delete the lock files or kill dpkg while it's actually running. That can leave packages half installed and break the package database.

## Why

apt and dpkg take a lock on these files so two processes can't change installed packages at the same time. The error just means the lock is taken.
