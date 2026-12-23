
# Long-range electrostatics: Particle-Mesh Ewald

Coulomb interactions decay as $r^{-1}$ — too slowly to truncate at a cutoff
without artifacts. **Ewald summation** splits the electrostatic energy into a
fast-converging **real-space** part and a **reciprocal-space** part using a
Gaussian charge-screening parameter $\alpha$:

$$\frac{q_iq_j}{r} = \underbrace{\frac{q_iq_j\,\mathrm{erfc}(\alpha r)}{r}}_{\text{short range}} + \underbrace{\text{(reciprocal-space sum)}}_{\text{long range}}.$$

The complementary error function $\mathrm{erfc}(\alpha r)$ damps the short-range
term so it can use a cutoff; the smooth long-range part is summed efficiently in
Fourier space. **Particle-Mesh Ewald (PME)** interpolates charges onto a grid and
uses the **FFT**, cutting cost from $O(N^2)$ to $O(N\log N)$. PME is the default
for periodic biomolecular MD; **Particle-Particle Particle-Mesh (PPPM)** is the
analogous LAMMPS method.

The screened short-range term decays rapidly thanks to the complementary error
function:

```plot
{"title": "Ewald real-space damping of Coulomb (alpha = 1)", "xLabel": "separation r", "yLabel": "screened energy (relative)", "xRange": [0.3, 4], "yRange": [0, 3], "grid": true, "functions": [{"expr": "exp(-x)/x", "label": "erfc-like decay -> cutoff OK", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  C["Coulomb 1/r"] --> SPLIT["Ewald split (alpha)"]
  SPLIT --> RS["Real space: erfc, short, cutoff"]
  SPLIT --> KS["Reciprocal space: smooth"]
  KS --> GRID["PME: charges on grid"]
  GRID --> FFT["FFT -> O(N log N)"]
```

**Next:** putting the molecule in water — solvation.
