
# Isomers and intermolecular forces

**Isomers** share a molecular formula but differ in structure. *Constitutional*
(structural) isomers differ in connectivity — butane vs isobutane both are
C₄H₁₀. *Stereoisomers* share connectivity but differ in spatial arrangement
(covered in depth in the Intermediate course). The number of constitutional
isomers explodes with carbon count, which is why nomenclature matters.

Physical properties are governed by **intermolecular forces (IMFs)**, in order of
typical strength:

- **London dispersion** — induced-dipole, present in all molecules; grows with
  surface area and polarizability (so boiling point rises with chain length).
- **Dipole–dipole** — between permanent dipoles (e.g. ketones, halides).
- **Hydrogen bonding** — a strong dipole interaction when H is bonded to N, O or
  F; it makes alcohols and acids boil far higher than alkanes of similar mass.

Boiling point climbs roughly linearly with the number of carbons in a homologous
series, as dispersion forces accumulate:

```plot
{"title": "Boiling point of n-alkanes vs chain length", "xLabel": "number of carbons", "yLabel": "boiling point (°C)", "xRange": [1, 10], "yRange": [-180, 180], "grid": true, "functions": [{"expr": "-180 + 35*x", "label": "n-alkane trend", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  IMF["Intermolecular forces"] --> D["London dispersion (all; grows with size)"]
  IMF --> DD["Dipole-dipole (polar groups)"]
  IMF --> HB["Hydrogen bonding (N/O/F-H): highest bp & solubility"]
```

**Next:** check your understanding of structure and bonding.
