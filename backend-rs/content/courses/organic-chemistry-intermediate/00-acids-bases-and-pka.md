
# Acids, bases and pKa

Most organic reactions are, at heart, electrons flowing from a base/nucleophile
to an acid/electrophile. The **Brønsted–Lowry** view (proton donor/acceptor) is
quantified by the acid dissociation constant $K_a$ and its log scale
$\mathrm{p}K_a = -\log_{10} K_a$. A *lower* pKa means a *stronger* acid. For a
reaction $\mathrm{HA} + \mathrm{B}^- \rightleftharpoons \mathrm{A}^- + \mathrm{HB}$,
equilibrium favours formation of the **weaker** acid (higher pKa).

Acidity reflects the stability of the conjugate base $\mathrm{A}^-$. Stabilizing
factors: electronegative atom bearing the charge, larger atom (size), resonance
delocalization, and electron-withdrawing inductive groups. Carboxylic acids
(pKa ≈ 4–5) are far more acidic than alcohols (pKa ≈ 16) because the carboxylate
is resonance-stabilized.

The fraction of a weak acid that is deprotonated follows the
**Henderson–Hasselbalch** relationship; plotting it against pH gives the familiar
sigmoidal titration curve centred on the pKa:

```plot
{"title": "Fraction deprotonated vs pH (pKa = 5)", "xLabel": "pH", "yLabel": "fraction A- (deprotonated)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "[A-]/[HA]+[A-]", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  HA["HA (acid)"] -->|"lose H+"| A["A- (conjugate base)"]
  A -->|"stabilized by: EN, size, resonance, induction"| S["lower pKa = stronger acid"]
```

**Next:** representing electron flow with curved arrows.
