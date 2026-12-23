# Registries, BuildKit & orchestration

## Registries

Images are shared through registries (Docker Hub, GHCR, ECR):

```bash
docker tag myapp:1.0 ghcr.io/acme/myapp:1.0
docker push ghcr.io/acme/myapp:1.0
docker pull ghcr.io/acme/myapp:1.0
```

Tag immutably (a git SHA or version), not just `latest`, so deploys are
reproducible.

## BuildKit & multi-arch

Modern builds use **BuildKit** (`buildx`) for caching, secrets, and building
for multiple CPU architectures:

```bash
docker buildx build --platform linux/amd64,linux/arm64 -t ghcr.io/acme/myapp:1.0 --push .
```

## Beyond a single host

`docker compose` runs containers on **one** machine. To run across many
machines with self-healing, scaling, and rolling updates, you hand off to an
**orchestrator** — Kubernetes.

**Next:** test what you've learned. Then start the Kubernetes track.
