
# Reproducible environments with Nix

A `Dockerfile` that runs `apt-get install` is only as reproducible as the
upstream repositories on build day. **Nix** goes further: it builds every
dependency from a pinned set of sources, identified by content hash, into an
isolated store — so the *same* inputs always yield a **bit-for-bit identical**
environment.

```nix
# flake.nix (excerpt)
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.05";
  outputs = { nixpkgs, ... }: {
    devShells.default = nixpkgs.legacyPackages.x86_64-linux.mkShell {
      packages = [ python312 python312Packages.numpy python312Packages.pandas ];
    };
  };
}
```

The committed `flake.lock` pins the exact revision of *all* sources, the key to
reproducibility:

```mermaid
flowchart LR
  Lock[flake.lock pins inputs] --> Build[Build from content-hashed sources]
  Build --> Store[/nix/store/hash-pkg/]
  Store --> Same[Identical env on any machine]
```

The broader idea is **lock files everywhere**: `uv.lock`, `poetry.lock`,
`renv.lock`, `conda-lock` and `flake.lock` all record a fully *resolved*
dependency graph, not just top-level requests. A lock file plus a container or
Nix flake is today's gold standard for a portable scientific environment.

**Next:** FAIR data principles.
