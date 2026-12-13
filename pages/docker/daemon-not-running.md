+++
id = "docker-daemon-not-running"
title = "Cannot connect to the Docker daemon"
tools = ["docker", "docker-compose"]
match = [
  'Cannot connect to the Docker daemon at (?P<socket>\S+?)\.? Is the docker daemon running\?',
  'error during connect: .*open //\./pipe/(?:docker_engine|dockerDesktopLinuxEngine): The system cannot find the file specified',
]
examples = [
  'Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?',
  'error during connect: Get "http://%2F%2F.%2Fpipe%2FdockerDesktopLinuxEngine/v1.46/containers/json": open //./pipe/dockerDesktopLinuxEngine: The system cannot find the file specified.',
]
see_also = ["docker-socket-permission-denied"]
+++

## What happened

The `docker` command is only a client. It talks to a background service, the Docker daemon, and nothing answered at {socket}. Usually the daemon isn't started yet: Docker Desktop is closed, or the `docker` service is stopped on a Linux box.

## Fix

On macOS or Windows, start Docker Desktop and wait until it says it's running, then try again.

On Linux, start the service and make it start on boot:

```sh
sudo systemctl start docker
sudo systemctl enable docker
systemctl status docker      # should say "active (running)"
```

If it won't start, the log says why:

```sh
journalctl -u docker --no-pager | tail -n 50
```

If the daemon is running but you still get this, check that the CLI points at the right place:

```sh
docker context ls
echo $DOCKER_HOST
```

An old `DOCKER_HOST` or a stale context (for example from rootless Docker, Colima or a remote host) sends the client to a socket where nothing is listening. `unset DOCKER_HOST` or `docker context use default` puts it back.

## Why

The CLI sends every command to the daemon over a Unix socket (or a named pipe on Windows). If that socket doesn't exist or nobody is listening on it, there is nothing for the client to talk to.
