+++
id = "docker-port-already-allocated"
title = "Port is already allocated"
tools = ["docker", "docker-compose"]
match = [
  'Bind for (?:[\d.]+|\[?::\]?):(?P<port>\d+) failed: port is already allocated',
  'Ports are not available: exposing port TCP [\d.]+:(?P<port>\d+)',
]
examples = [
  'docker: Error response from daemon: driver failed programming external connectivity on endpoint web (3f9a1c2b7d4e): Bind for 0.0.0.0:8080 failed: port is already allocated.',
  'Error response from daemon: Ports are not available: exposing port TCP 0.0.0.0:5432 -> 0.0.0.0:0: listen tcp 0.0.0.0:5432: bind: address already in use',
]
see_also = ["node-eaddrinuse"]
+++

## What happened

You asked Docker to publish port {port} on the host, but something already holds it. Most of the time it's another container, often an old copy of the same one that's still running, or a Compose project you forgot to stop.

## Fix

Look for a container that already publishes the port:

```sh
docker ps --filter "publish={port}"
```

Stop it if it's yours:

```sh
docker stop <container>
# or, from the other project's folder
docker compose down
```

If no container has it, a normal program does:

```sh
sudo lsof -i :{port}           # macOS / Linux
```

```powershell
Get-NetTCPConnection -LocalPort {port} | Select-Object OwningProcess   # Windows
```

Or map the container to a different host port, for example `-p 8081:80` instead of `-p 8080:80`.

## Why

Publishing a port makes Docker listen on that host port and forward traffic into the container. Only one listener can own a host port at a time, so the second one fails.
