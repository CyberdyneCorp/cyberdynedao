# Package and build tooling

Reproducibility extends to **how software is built and installed**. Linux
distributions ship system package managers (`apt` on Debian/Ubuntu, `dnf` on
Fedora) that resolve dependencies and install precompiled binaries:

```bash
sudo apt update && sudo apt install build-essential samtools
```

Many scientific tools are distributed as **source** and built with the classic
trio. `make` reads a `Makefile` of *targets*, *prerequisites*, and *recipes*,
rebuilding only what changed — the same dependency-graph idea behind every
modern pipeline:

```bash
./configure --prefix=$HOME/.local   # detect the system, set install path
make -j4                            # compile, 4 parallel jobs
make install                        # place binaries on PATH
```

Modern Python projects declare their build in `pyproject.toml` and install with
`pip install .` or `uv`. The unifying principle is a **declarative spec**: state
*what* you depend on and *what* outputs you need, and let the tool figure out the
order and skip unchanged work.

```mermaid
flowchart LR
    src[source code] --> conf[./configure]
    conf --> mk[make: build only changed targets]
    mk --> inst[make install -> PATH]
    pyproj[pyproject.toml] --> pip[pip install .]
```

**Next:** check your knowledge.
