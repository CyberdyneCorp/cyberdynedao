
# Scoring functions: families and form

A **scoring function** estimates how good a pose is, ideally approximating
$\Delta G_{bind}$. There are four classical families. **Force-field-based** scores
sum physics terms — van der Waals (Lennard-Jones), electrostatics (Coulomb) and
sometimes explicit hydrogen bonds. **Empirical** scores (e.g. Glide, ChemScore)
fit weighted terms — H-bonds, hydrophobic contact, rotatable-bond penalty — to
experimental affinities. **Knowledge-based** (statistical-potential) scores derive
pairwise atom-type potentials from observed distances in the PDB. **Machine
-learning** scores (covered in Advanced) learn the mapping from descriptors.

```mermaid
flowchart TB
  SF["Scoring function"] --> FF["Force-field based"]
  SF --> EMP["Empirical / regression"]
  SF --> KB["Knowledge-based\n(PDB statistics)"]
  SF --> ML["Machine learning"]
```

The van der Waals term is the familiar **Lennard-Jones** potential, attractive at
medium range and steeply repulsive when atoms clash:

$$V_{LJ}(r) = 4\varepsilon\left[\left(\frac{\sigma}{r}\right)^{12} - \left(\frac{\sigma}{r}\right)^{6}\right]$$

```plot
{"title": "Lennard-Jones interaction vs distance", "xLabel": "distance r (sigma units)", "yLabel": "energy / epsilon", "xRange": [0.9, 3], "yRange": [-1.2, 2], "grid": true, "functions": [{"expr": "4*((1/x)^12-(1/x)^6)", "label": "V_LJ", "color": "#2563eb"}]}
```

No scoring function is perfect. They trade speed against accuracy and are tuned for
either **pose prediction** (geometry) or **affinity ranking** — rarely both well.

**Next:** how engines search the vast space of poses.
