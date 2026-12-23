
# Dose, potency and the therapeutic window

Binding is necessary but not sufficient; what matters clinically is the
**dose–response** relationship. As concentration rises, response increases and
then plateaus, giving the characteristic sigmoidal curve (linear on a log-dose
axis). Two parameters summarize it:

- **Potency**, the **EC₅₀** (or IC₅₀ for inhibition) — the concentration giving
  half-maximal effect. Lower EC₅₀ = more potent.
- **Efficacy**, the maximal effect $E_{max}$ a drug can produce.

A full agonist reaches $E_{max}$; a *partial agonist* plateaus below it; an
*antagonist* produces no effect alone but blocks the agonist.

Safety is captured by the **therapeutic window**, the gap between the effective
dose and the toxic dose. The **therapeutic index** $TI = \mathrm{TD}_{50} /
\mathrm{ED}_{50}$ (or $\mathrm{LD}_{50}/\mathrm{ED}_{50}$) measures it: a larger
index means a safer drug. The efficacy curve, plotted against log dose, is the
canonical sigmoid:

```plot
{"title": "Sigmoidal dose-response (log dose)", "xLabel": "log dose", "yLabel": "response (fraction of Emax)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  D["Increasing dose"] --> EFF["Therapeutic effect (ED50)"]
  D --> TOX["Toxic effect (TD50)"]
  EFF --> TI["Therapeutic index = TD50 / ED50"]
  TOX --> TI
```

**Next:** check your understanding of drug-likeness and binding.
