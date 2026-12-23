
# How drugs bind their targets

A drug works by binding a **target** — most often a protein (receptor, enzyme,
ion channel or transporter) — and changing its activity. Binding is governed by
**molecular recognition**: the ligand and pocket must be complementary in *shape*
and in *chemistry*. The non-covalent forces involved, from weak to strong:

- **van der Waals / hydrophobic** contacts — many small, additive interactions;
  burying greasy surface releases ordered water (the hydrophobic effect).
- **Hydrogen bonds** — directional, ~2–8 kJ/mol each, decisive for specificity.
- **Electrostatic / salt bridges** — between charged groups, strong but
  desolvation-costly.
- **π-stacking and cation–π** — between aromatic systems and charges.

Binding affinity is reported as the **dissociation constant** $K_d$ (or $K_i$ for
inhibitors): a *lower* $K_d$ means *tighter* binding. It relates to free energy by
$\Delta G = RT\ln K_d$, so each ~1.4 kcal/mol gain at room temperature improves
affinity tenfold. The fraction of target occupied follows a saturable binding
isotherm in ligand concentration:

```plot
{"title": "Receptor occupancy vs ligand concentration (Kd = 1)", "xLabel": "[ligand] / Kd", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy = L/(L+Kd)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  L["Ligand"] -->|"shape + chemical complementarity"| C["Ligand-target complex"]
  C --> VDW["van der Waals / hydrophobic"]
  C --> HB["hydrogen bonds"]
  C --> ION["salt bridges / cation-pi"]
  C --> EFF["altered target activity"]
```

**Next:** turning binding into a measurable, useful dose.
