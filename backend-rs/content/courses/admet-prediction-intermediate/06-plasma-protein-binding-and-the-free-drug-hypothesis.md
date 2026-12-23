# Plasma protein binding and the free drug hypothesis

Only **unbound** drug can cross membranes, bind targets, and be cleared. Much of
a drug in blood is reversibly bound to plasma proteins — mainly **albumin**
(acids) and **α1-acid glycoprotein** (bases). The **fraction unbound** is

$$f_u=\frac{C_{free}}{C_{total}}$$

The **free drug hypothesis** states that at steady state the unbound
concentration in plasma equals that at the site of action, so $f_u$ — not total
concentration — drives both efficacy and clearance.

```plot
{"title": "Bound fraction vs binding affinity (saturable)", "xLabel": "Protein affinity (relative)", "yLabel": "Fraction bound", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturable binding", "color": "#dc2626"}]}
```

Binding is measured by **equilibrium dialysis** or ultrafiltration. A highly
bound drug (e.g. $f_u = 0.01$) has only 1% free, but this does **not**
automatically mean low efficacy — what matters is the absolute free
concentration. Importantly, optimizing a molecule for "lower protein binding"
alone is usually a red herring; binding and clearance co-vary so that free
exposure often stays similar. Predictive models estimate $f_u$ from
lipophilicity and charge, since acidic, lipophilic drugs bind albumin strongly.

**Next:** building QSAR/QSPR models for ADMET.
