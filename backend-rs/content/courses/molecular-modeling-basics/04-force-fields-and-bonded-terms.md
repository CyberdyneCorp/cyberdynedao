
# Force fields and bonded terms

Computing $E$ from quantum mechanics for every geometry is expensive. A **force
field** instead approximates the energy with simple analytical functions of the
geometry plus fitted **parameters**. The total energy splits into **bonded** and
**non-bonded** contributions; this lesson covers the bonded ones.

Bond stretching and angle bending are usually **harmonic** (Hooke's law):
$$E_{bond} = \frac{1}{2} k_b (r - r_0)^2, \qquad E_{angle} = \frac{1}{2} k_\theta (\theta - \theta_0)^2$$
where $r_0$ and $\theta_0$ are equilibrium values and $k_b, k_\theta$ are stiffness
constants. **Torsions** (dihedrals) use a periodic cosine series,
$E_{tors} = \sum_n \frac{V_n}{2}\,[1 + \cos(n\phi - \gamma)]$, capturing the
multiple minima a rotatable bond can adopt.

```mermaid
flowchart TB
  FF["Force field energy"] --> BOND["Bond stretch: harmonic"]
  FF --> ANG["Angle bend: harmonic"]
  FF --> TORS["Torsion: cosine series"]
  FF --> NB["Non-bonded (next lesson)"]
```

Widely used biomolecular force fields include **AMBER**, **CHARMM**, **OPLS** and
**GROMOS**; **MMFF94** and **GAFF** target small molecules. The harmonic bond term
makes a parabola around the equilibrium length — accurate near $r_0$, but it can
never break a bond:

```plot
{"title": "Harmonic bond-stretch energy", "xLabel": "bond length r (A)", "yLabel": "energy (relative)", "xRange": [0, 4], "yRange": [0, 5], "grid": true, "functions": [{"expr": "(x-1.5)^2", "label": "0.5 k (r - r0)^2, r0 = 1.5 A", "color": "#2563eb"}]}
```

**Next:** the non-bonded forces between atoms that are not bonded.
