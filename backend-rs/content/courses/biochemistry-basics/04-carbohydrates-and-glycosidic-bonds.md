
# Carbohydrates and glycosidic bonds

Carbohydrates have the empirical formula $(\mathrm{CH_2O})_n$. The simplest are
**monosaccharides** — glucose, fructose and galactose are all $\mathrm{C_6H_{12}
O_6}$ isomers. In water glucose cyclises into a six-membered pyranose ring,
existing as interconverting $\alpha$ and $\beta$ **anomers** that differ only at
the anomeric carbon.

Two sugars join by a **glycosidic bond**, a condensation that releases water.
Linkage geometry matters enormously: $\alpha(1\!\to\!4)$ links give digestible,
helical **starch** and **glycogen**, while $\beta(1\!\to\!4)$ links give the
straight, hydrogen-bonded chains of **cellulose** that humans cannot digest. The
same monomer, opposite biology.

```mermaid
flowchart LR
  G["Glucose monomers"] -->|"α(1→4)"| ST["Starch / glycogen — energy store"]
  G -->|"β(1→4)"| CE["Cellulose — structural fibre"]
  G -->|"oxidation"| ATP["Catabolism → ATP"]
```

Polysaccharide length lets cells store glucose without raising osmotic pressure,
since one large polymer counts as a single solute particle. The energy released
per gram on full oxidation is roughly constant (~17 kJ/g) across simple
carbohydrates, scaling with mass:

```plot
{"title": "Energy released by carbohydrate oxidation", "xLabel": "mass oxidised (g)", "yLabel": "energy (kJ)", "xRange": [0, 10], "yRange": [0, 180], "grid": true, "functions": [{"expr": "17*x", "label": "≈ 17 kJ/g", "color": "#16a34a"}]}
```

Sugars also decorate proteins and lipids (**glycosylation**), tagging them for
recognition, trafficking and immune identity (the ABO blood groups).

**Next:** lipids and the membranes that compartmentalise the cell.
