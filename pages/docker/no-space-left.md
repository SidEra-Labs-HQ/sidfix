+++
id = "docker-no-space-left"
title = "No space left on device during docker build or pull"
tools = ["docker", "docker-compose", "buildkit"]
match = [
  '(?:/var/lib/docker|failed to solve|failed to register layer|failed to copy|buildkit).*no space left on device',
]
examples = [
  'failed to register layer: Error processing tar file(exit status 1): write /usr/lib/x86_64-linux-gnu/libLLVM-15.so.1: no space left on device',
  'ERROR: failed to solve: write /var/lib/docker/buildkit/content/ingest/3b1e2c9f/data: no space left on device',
]
+++

## What happened

The disk that holds Docker's data ran out of room while building or pulling an image. Old images, stopped containers, unused volumes and the build cache pile up fast, and Docker never cleans them on its own.

## Fix

See where the space went:

```sh
docker system df
df -h /var/lib/docker
```

Remove the build cache and anything not used by a container. This is usually enough:

```sh
docker builder prune
docker image prune -a
docker container prune
```

`docker system prune -a` does all of that in one go. Add `--volumes` only if you're sure no volume holds data you need, because deleted volumes are gone for good.

On Docker Desktop, the Linux VM has its own disk limit. If pruning isn't enough, raise it under Settings > Resources > Disk image size.

## Why

Every layer, cache entry and container filesystem lives under `/var/lib/docker` (or inside Docker Desktop's VM disk). When that filesystem is full, any write in the build fails with `ENOSPC`.
