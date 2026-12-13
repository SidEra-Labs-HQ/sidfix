+++
id = "linux-sudo-unable-to-resolve-host"
title = "sudo: unable to resolve host"
tools = ["sudo"]
platforms = ["linux"]
match = [
  'sudo: unable to resolve host (?P<host>[^\s:]+)',
]
examples = [
  'sudo: unable to resolve host myserver: Name or service not known',
  'sudo: unable to resolve host ip-172-31-5-20: Temporary failure in name resolution',
]
+++

## What happened

The machine's hostname is `{host}`, but `/etc/hosts` doesn't list it, so the system can't look up its own name. It usually shows up right after you change the hostname, or on a cloud VM or container image where the hostname was set without updating `/etc/hosts`. The command still runs; sudo just warns and is slow first.

## Fix

Check the current hostname and the hosts file:

```sh
hostname
cat /etc/hosts
```

Add the hostname to the `127.0.1.1` line (Debian and Ubuntu use that one; add the line if it's missing):

```sh
echo "127.0.1.1 {host}" | sudo tee -a /etc/hosts
```

If you meant to rename the machine, set the name and fix the hosts file to match:

```sh
sudo hostnamectl set-hostname newname
sudo sed -i 's/{host}/newname/g' /etc/hosts
```

On cloud images managed by cloud-init, `/etc/hosts` may be rewritten at boot. Set `manage_etc_hosts: true` in the cloud-init config, or edit `/etc/cloud/templates/hosts.debian.tmpl`, so your fix survives a reboot.

## Why

sudo looks up the local hostname to match it against host-specific rules in `sudoers`. If neither `/etc/hosts` nor DNS knows that name, the lookup fails and sudo prints this warning.
