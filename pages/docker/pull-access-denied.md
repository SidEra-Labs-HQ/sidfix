+++
id = "docker-pull-access-denied"
title = "pull access denied, repository does not exist"
tools = ["docker", "docker-compose"]
match = [
  'pull access denied for (?P<image>[^\s,]+), repository does not exist or may require \x27docker login\x27',
]
examples = [
  '''Error response from daemon: pull access denied for myapp, repository does not exist or may require 'docker login': denied: requested access to the resource is denied''',
  '''docker: Error response from daemon: pull access denied for mycompany/api, repository does not exist or may require 'docker login'.''',
]
+++

## What happened

Docker tried to download `{image}` from a registry and the registry said no. Either the name is wrong, the image only exists on your machine, or it's private and you're not logged in.

## Fix

Check the spelling and the full name. Without a registry host, Docker looks on Docker Hub, and without a namespace it looks under `library/`:

```sh
docker search {image}
```

If you built the image yourself, make sure it exists locally under exactly that name and tag:

```sh
docker images | grep {image}
```

Compose tries to pull a service's image if it isn't found locally. If the service should be built, give it a `build:` section, or run `docker compose build` first.

If it's a private image, log in to the registry that hosts it:

```sh
docker login                     # Docker Hub
docker login ghcr.io             # GitHub, use a personal access token
```

## Why

Registries return the same "denied" answer for "doesn't exist" and "you can't see it", so they don't leak which private repos exist. That's why the message lists both possibilities.
