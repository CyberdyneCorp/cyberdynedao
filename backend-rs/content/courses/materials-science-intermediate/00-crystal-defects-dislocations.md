
# Crystal defects & dislocations

Real crystals are never perfect, and it is the **defects** that govern
mechanical behaviour. They are classified by dimensionality:

- **0-D (point):** vacancies, interstitials, substitutional atoms. The
  equilibrium vacancy fraction follows an Arrhenius law,
  $n_v/N = \exp(-Q_v/k_BT)$.
- **1-D (line):** **dislocations** — edge and screw. These are the carriers of
  **plastic deformation**.
- **2-D (planar):** **grain boundaries**, free surfaces, twin and phase
  boundaries.
- **3-D (volume):** voids, inclusions, precipitates.

The crucial insight: a crystal deforms plastically not by ripping all bonds
across a plane at once (which would need its huge theoretical strength), but by
**gliding one dislocation line** through the lattice — like moving a rug ripple
instead of dragging the whole rug. This is why real yield strengths are 10–100×
**below** the ideal bond-breaking strength.

```mermaid
flowchart TB
  D["Crystal defects"] --> P0["0-D: vacancies, interstitials"]
  D --> P1["1-D: dislocations (edge, screw) -> plasticity"]
  D --> P2["2-D: grain boundaries, twins"]
  D --> P3["3-D: voids, precipitates"]
```

The slip plane (the resolved shear stress on a slip system is the **Schmid
law**, $\tau_R = \sigma\cos\phi\cos\lambda$) and the **Burgers vector** $\mathbf{b}$
quantify a dislocation's slip. Computing the equilibrium vacancy concentration:

```python
import numpy as np
kB = 8.617e-5          # eV/K
Qv = 0.9               # vacancy formation energy, eV (Cu ~0.9)
T  = np.array([300., 600., 900., 1200.])
nv_over_N = np.exp(-Qv / (kB * T))
for t, f in zip(T, nv_over_N):
    print(f"T={t:6.0f} K   n_v/N = {f:.3e}")
# vacancies multiply by orders of magnitude as T rises -> faster diffusion
```

**Next:** how we deliberately obstruct dislocations to make metals stronger.
