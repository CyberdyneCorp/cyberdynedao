
# High-performance computing and parallel scaling

Industrial CFD runs on clusters via **domain decomposition**: the mesh is split
into partitions (one per MPI rank), each solving its subdomain and exchanging
**halo/ghost cell** data at partition boundaries every iteration. Partitioners
(METIS, Scotch) minimise the cut to reduce communication.

Scaling is bounded by **Amdahl's law** for a fixed problem (strong scaling): with
parallel fraction $P$ on $N$ cores the speedup is

$$S(N)=\frac{1}{(1-P)+P/N},$$

so even 95% parallel work caps speedup at 20x. **Weak scaling** (grow the problem
with $N$, Gustafson's law) is the realistic target for CFD: keep cells-per-core
roughly constant (often 50k-200k) and communication overhead stays bounded.

```plot
{"title": "Amdahl's law: speedup vs cores (P = 0.95)", "xLabel": "number of cores N", "yLabel": "speedup S(N)", "xRange": [1, 64], "yRange": [0, 20], "grid": true, "functions": [{"expr": "1/((1-0.95)+0.95/x)", "label": "S = 1/((1-P)+P/N)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  MESH["Global mesh"] --> DD["Decompose (METIS/Scotch)"]
  DD --> R0["Rank 0 subdomain"]
  DD --> R1["Rank 1 subdomain"]
  R0 <-->|halo exchange (MPI)| R1
  R0 --> ASM["Solve + reduce"]
  R1 --> ASM
```

```python
import numpy as np

# Pick core count to keep ~100k cells/core, report Amdahl speedup
cells, target_per_core, P = 8_000_000, 100_000, 0.92
N = max(1, cells // target_per_core)
S = 1/((1-P) + P/N)
print(f"{N} cores, ~{cells//N:,} cells/core, Amdahl speedup ~{S:.1f}x")
```

**Next:** automatically improving the design — adjoint optimisation.
