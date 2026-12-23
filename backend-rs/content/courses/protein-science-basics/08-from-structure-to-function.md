
# From structure to function

A protein's job is dictated by its shape. A precisely arranged surface pocket —
the **binding site** or **active site** — recognises a partner molecule (the
**ligand** or **substrate**) through complementary shape and chemistry. This is
the **structure-function** principle: enzymes catalyse, antibodies recognise,
motors move and channels gate because their folds position the right atoms in the
right places.

Binding is described by an equilibrium. For $\mathrm{E} + \mathrm{L}
\rightleftharpoons \mathrm{EL}$, the **dissociation constant** is $K_d =
[\mathrm{E}][\mathrm{L}]/[\mathrm{EL}]$; a smaller $K_d$ means tighter binding.
The fraction of protein bound rises hyperbolically with free ligand and equals
0.5 when $[\mathrm{L}] = K_d$.

```mermaid
flowchart LR
  SEQ["Sequence"] --> FOLD["Fold"] --> SITE["Active/binding site"]
  SITE --> BIND["Specific ligand binding"]
  BIND --> FUNC["Catalysis / recognition / transport"]
```

The hyperbolic saturation of binding sites is the foundation for both enzyme
kinetics and pharmacology:

```plot
{"title": "Fractional saturation vs free ligand", "xLabel": "[L] / Kd", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "theta = [L]/([L]+Kd)", "color": "#16a34a"}]}
```

**Next:** check your understanding of protein fundamentals.
