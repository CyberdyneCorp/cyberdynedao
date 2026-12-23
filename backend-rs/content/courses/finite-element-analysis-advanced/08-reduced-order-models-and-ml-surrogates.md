
# Reduced-order models and ML surrogates

Full FEM is expensive for many-query tasks — design sweeps, optimization, real-time
digital twins. **Reduced-order models (ROMs)** project the huge system onto a small
basis. **Proper orthogonal decomposition (POD)** extracts dominant modes from
**snapshots** (full solutions at sampled parameters) via the SVD, then solves a
tiny reduced system $\boldsymbol{\Phi}^{\mathsf T}\mathbf{K}\boldsymbol{\Phi}\,
\mathbf{a} = \boldsymbol{\Phi}^{\mathsf T}\mathbf{F}$.

```python
import numpy as np

# POD basis from FEM snapshots; energy captured by leading modes
rng = np.random.default_rng(0)
snapshots = rng.standard_normal((500, 40))      # 500 DOFs x 40 parameter samples
U, S, _ = np.linalg.svd(snapshots, full_matrices=False)
energy = np.cumsum(S ** 2) / np.sum(S ** 2)
r = int(np.searchsorted(energy, 0.99) + 1)
print(f"modes for 99% energy: {r} (vs 500 DOFs) -> {500 // r}x reduction")
Phi = U[:, :r]                                  # reduced basis
```

```plot
{"title": "POD: captured energy vs number of retained modes", "xLabel": "number of modes", "yLabel": "cumulative energy fraction", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-0.4*x)", "label": "energy saturates quickly", "color": "#16a34a"}]}
```

Beyond projection, **ML surrogates** (Gaussian processes, neural networks) learn
the map from design parameters to responses directly; **physics-informed neural
networks (PINNs)** and **graph neural networks** on meshes are active research for
fast, differentiable solvers. These complement, not replace, FEM — trained on it
and validated against it.

```mermaid
flowchart LR
  FEM["Full FEM (snapshots)"] --> POD["POD / SVD basis"]
  POD --> ROM["Reduced-order model"]
  FEM --> ML["Train ML surrogate"]
  ROM --> Q["Fast many-query: optimization, digital twin"]
  ML --> Q
```

**Next:** letting the solver design the part — topology optimization.
