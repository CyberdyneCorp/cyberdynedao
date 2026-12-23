
# Materials selection & Ashby charts

With metals, ceramics, polymers and composites on the table, **how do you
choose?** The **Ashby method** (Cambridge) makes selection systematic via
**material property charts** and **performance indices**.

A performance index is a material-property group that, when maximised, optimises a
design objective under a constraint. The derivation: write the objective (e.g.
mass), substitute the constraint (e.g. required stiffness), and collect the
material terms.

- **Stiff, light tie-rod:** maximise $E/\rho$.
- **Stiff, light beam (bending):** maximise $E^{1/2}/\rho$.
- **Strong, light beam:** maximise $\sigma_y^{2/3}/\rho$.

On a log-log $E$ vs $\rho$ chart, a line of slope 2 represents constant
$E^{1/2}/\rho$; sliding it toward the top-left picks the best materials for a light
stiff beam:

```plot
{"title": "Ashby selection line: constant E^(1/2)/rho (log axes)", "xLabel": "density rho (rel.)", "yLabel": "modulus E (rel.)", "xRange": [1, 10], "yRange": [1, 100], "grid": true, "functions": [{"expr": "x^2", "label": "guideline slope 2: E = C*rho^2 (beam index)", "color": "#16a34a"}]}
```

```python
import numpy as np
mats = ["steel", "Al alloy", "CFRP", "wood"]
E    = np.array([200., 70., 120., 12.])    # GPa
rho  = np.array([7.85, 2.7, 1.6, 0.6])     # g/cm^3
index = np.sqrt(E) / rho                    # light stiff beam index
for m, i in sorted(zip(mats, index), key=lambda p: -p[1]):
    print(f"{m:9s}  E^0.5/rho = {i:.2f}")
# higher index -> lighter beam at equal stiffness
```

Selection also weighs cost, manufacturability, corrosion and recyclability —
multi-objective trade-offs that modern tools (CES, Granta) and optimisation
handle. The final lesson takes this to computation and ML.

**Next:** computing and discovering materials — DFT, CALPHAD, ICME and ML.
