+++
id = "docker-socket-permission-denied"
title = "Permission denied on the Docker socket"
tools = ["docker", "docker-compose"]
platforms = ["linux"]
match = [
  'permission denied while trying to connect to the [Dd]ocker (?:daemon socket|API) at (?P<socket>[^\s:]+:///?[^\s:]+)',
  'dial unix (?P<socket>/\S*docker\.sock): connect: permission denied',
]
examples = [
  'permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock: Get "http://%2Fvar%2Frun%2Fdocker.sock/v1.24/containers/json": dial unix /var/run/docker.sock: connect: permission denied',
  'permission denied while trying to connect to the docker API at unix:///var/run/docker.sock',
]
see_also = ["docker-daemon-not-running"]
+++

## What happened

The Docker daemon is running, but your user isn't allowed to open its socket at {socket}. This is the normal state right after installing Docker on Linux: only root and members of the `docker` group can use it.

## Fix

Add yourself to the `docker` group, then start a new login session so the group applies:

```sh
sudo usermod -aG docker $USER
newgrp docker        # or log out and back in
docker run --rm hello-world
```

Know what this costs: anyone in the `docker` group can start a container that mounts `/` and is effectively root on the machine. Only add users you'd trust with `sudo`.

If you don't want that, either keep using `sudo docker ...`, or install rootless Docker and point the CLI at your own socket:

```sh
export DOCKER_HOST=unix:///run/user/$(id -u)/docker.sock
```

Don't `chmod 666 /var/run/docker.sock`. It gives every user and process on the box root-level access, and it resets when the daemon restarts anyway.

## Why

The socket file is owned by `root:docker` with mode `660`. Group changes only take effect in new login sessions, which is why it can still fail right after `usermod` until you log in again.
