+++
id = "docker-pull-rate-limit"
title = "Docker Hub pull rate limit (toomanyrequests)"
tools = ["docker", "docker-compose", "kubectl"]
match = [
  'toomanyrequests: You have reached your (?:unauthenticated )?pull rate limit',
]
examples = [
  'toomanyrequests: You have reached your pull rate limit. You may increase the limit by authenticating and upgrading: https://www.docker.com/increase-rate-limit',
  'Error response from daemon: toomanyrequests: You have reached your unauthenticated pull rate limit. https://www.docker.com/increase-rate-limit',
]
+++

## What happened

Docker Hub limits how many images you can pull in a time window. Anonymous pulls are counted per IP address, so a CI runner or an office behind one shared IP can hit the limit even if you only pulled a few images yourself.

## Fix

Log in. Even a free account gets a higher limit than anonymous pulls:

```sh
docker login
```

In CI, log in at the start of the job with a Docker Hub access token stored as a secret, not your password. In Kubernetes, add an `imagePullSecret` with your Hub credentials.

To pull less often:

- Reuse images that are already cached instead of using `--pull always` on every run.
- Pin tags so you don't re-pull `latest` each time.
- Use a pull-through cache or a mirror, such as your cloud provider's registry or `mirror.gcr.io` for popular official images.

Otherwise, wait. The limit resets after the window passes.

## Why

Docker Hub returns HTTP 429 with `toomanyrequests` once the pull count for your account or IP goes over the limit. The exact numbers change over time, so check Docker's docs for the current ones.
