
# Antibody structure and isotypes

An **antibody (immunoglobulin)** is a Y-shaped glycoprotein of two **heavy
chains** and two **light chains** linked by disulfide bonds. Each chain has a
**variable (V)** region forming the antigen-binding site and **constant (C)**
regions that define function.

```mermaid
flowchart TB
  AB["Immunoglobulin monomer"] --> FAB["2x Fab arms: antigen binding (V regions, CDRs)"]
  AB --> FC["Fc stem: effector function, receptor binding"]
  FAB --> CDR["CDR1/2/3 loops form the paratope"]
  FC --> ISO["Heavy chain class sets the isotype"]
```

The antigen-binding site is built from **complementarity-determining regions
(CDRs)** — three hypervariable loops per chain; **CDR3** is the most diverse and
contacts the **epitope** most intimately. The **affinity** of one Fab for its
epitope is described by the dissociation constant $K_d = k_{off}/k_{on}$; with
two arms, **avidity** can be far stronger.

The heavy-chain constant region defines the **isotype**:

| Isotype | Key role |
|---------|----------|
| IgM | first made; pentamer; strong complement activation |
| IgG | dominant in serum; opsonisation; crosses placenta |
| IgA | dimer in mucosal secretions |
| IgE | mast-cell arming; allergy and antiparasite |
| IgD | naive B-cell receptor |

Fractional saturation of binding sites follows a hyperbola in free antigen:

```plot
{"title": "Antibody site occupancy vs free antigen", "xLabel": "free antigen [Ag] (relative to Kd)", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy = [Ag]/([Ag]+Kd)", "color": "#2563eb"}]}
```

**Next:** quantify that binding precisely.
