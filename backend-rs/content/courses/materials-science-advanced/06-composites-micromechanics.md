
# Composites & micromechanics

A **composite** combines a stiff, strong **reinforcement** (carbon/glass fibre,
ceramic particles) in a **matrix** (polymer, metal, ceramic) to beat what either
phase achieves alone. The classic is **CFRP** — carbon fibre in epoxy.

Properties follow **micromechanics**. For stiffness along aligned continuous
fibres, the **rule of mixtures** (Voigt, iso-strain) gives an upper bound:

$$E_\parallel = V_f E_f + (1-V_f)E_m.$$

Transverse to the fibres the matrix dominates (Reuss, iso-stress lower bound):

$$\frac{1}{E_\perp} = \frac{V_f}{E_f} + \frac{1-V_f}{E_m}.$$

The strong **anisotropy** between these is why laminates are stacked in plies at
several angles. Longitudinal modulus rises **linearly** with fibre volume
fraction $V_f$ — the design lever:

```plot
{"title": "Rule of mixtures: longitudinal modulus vs fibre fraction", "xLabel": "fibre volume fraction V_f", "yLabel": "E_parallel (GPa)", "xRange": [0, 0.7], "yRange": [0, 250], "grid": true, "functions": [{"expr": "230*x + 3*(1-x)", "label": "E = Vf*Ef + (1-Vf)*Em", "color": "#2563eb"}]}
```

```python
import numpy as np
Ef, Em = 230.0, 3.0            # GPa: carbon fibre, epoxy
Vf = np.linspace(0, 0.6, 4)
E_par = Vf*Ef + (1-Vf)*Em                       # Voigt (upper)
E_perp = 1.0 / (Vf/Ef + (1-Vf)/Em)              # Reuss (lower)
for v, ep, et in zip(Vf, E_par, E_perp):
    print(f"Vf={v:.2f}  E_par={ep:6.1f}  E_perp={et:5.1f} GPa")
```

Composites trade superb specific stiffness/strength against cost, anisotropy and
hard-to-inspect failure modes (delamination) — addressed by selection methods next.

**Next:** choosing among all these classes — Ashby selection.
