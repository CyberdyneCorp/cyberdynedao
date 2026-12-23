
# Containers for reproducibility

Pinned packages still sit on *your* operating system, with *your* system
libraries. A **container** packages the application together with its entire
user-space environment, so it runs identically on a laptop, an HPC node, or the
cloud.

```dockerfile
FROM python:3.12-slim
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY src/ /work/src/
WORKDIR /work
ENTRYPOINT ["python", "src/run.py"]
```

```bash
docker build -t myanalysis:1.0 .
docker run --rm -v "$PWD/data:/work/data" myanalysis:1.0
```

```mermaid
flowchart TB
  Host[Host OS + kernel] --> Eng[Container runtime]
  Eng --> Img[Image: OS libs + Python + deps + code]
  Img --> Run[Identical container anywhere]
```

For shared HPC clusters where users lack root, **Apptainer/Singularity** runs
the *same* image without a privileged daemon and can convert Docker images
directly. Pin the base image by **digest** (`python:3.12-slim@sha256:...`), not a
moving tag, and archive the image (or its `Dockerfile` + lock file) so the
environment is itself reproducible years later.

**Next:** fully reproducible environments with Nix and lock files.
