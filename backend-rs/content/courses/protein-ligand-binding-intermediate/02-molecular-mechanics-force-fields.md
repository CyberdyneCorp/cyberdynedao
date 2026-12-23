
# Molecular mechanics force fields

Sampling millions of configurations demands a fast energy function. **Molecular
mechanics (MM)** force fields model atoms as balls and bonds as springs, summing
bonded and non-bonded terms:

$$U = \sum_{bonds} k_b (r-r_0)^2 + \sum_{angles} k_\theta(\theta-\theta_0)^2 + \sum_{dih} V_n[1+\cos(n\phi-\gamma)] + \sum_{i<j}\left[\frac{q_iq_j}{4\pi\varepsilon_0 r_{ij}} + 4\varepsilon_{ij}\!\left(\frac{\sigma^{12}}{r^{12}}-\frac{\sigma^{6}}{r^{6}}\right)\right]$$

Common protein force fields include **AMBER (ff14SB, ff19SB)**, **CHARMM36** and
**OPLS**; ligands are parameterised with **GAFF** or **CGenFF**. The non-bonded
electrostatic and van der Waals terms dominate protein-ligand interaction energy.

```plot
{"title": "Harmonic bond-stretch energy", "xLabel": "displacement r − r0 (Å)", "yLabel": "energy (kcal/mol)", "xRange": [-0.5, 0.5], "yRange": [0, 25], "grid": true, "functions": [{"expr": "100*x^2", "label": "U = k(r−r0)²", "color": "#16a34a"}]}
```

Classical force fields are fast but approximate: fixed partial charges miss
**polarisation**, and they cannot break bonds. Polarisable force fields (AMOEBA)
and ML potentials address this at higher cost.

**Next:** docking scoring functions.
