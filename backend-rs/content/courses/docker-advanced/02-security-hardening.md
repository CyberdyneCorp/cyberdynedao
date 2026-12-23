# Security & hardening

Containers share the host kernel, so a careless image is a real risk.

```dockerfile
FROM node:20-slim
RUN useradd -m app
USER app                       # don't run as root
```

Best practices:

- **Run as a non-root user** (`USER`) — root in the container is dangerous if
  it escapes.
- **Pin versions** (`node:20.11-slim`, not `latest`) for reproducible builds.
- **Don't bake secrets** into images or `ENV`; inject them at runtime
  (`--env-file`, Docker/K8s secrets, or BuildKit `--secret`).
- **Scan images** for known CVEs:

```bash
docker scout cves myapp:1.0
trivy image myapp:1.0
```

- Prefer **read-only** filesystems and drop Linux capabilities
  (`--read-only`, `--cap-drop ALL`) where you can.

A minimal base image (previous lesson) is itself a security win — fewer
packages, fewer vulnerabilities.

**Next:** registries, BuildKit, and the handoff to orchestration.
