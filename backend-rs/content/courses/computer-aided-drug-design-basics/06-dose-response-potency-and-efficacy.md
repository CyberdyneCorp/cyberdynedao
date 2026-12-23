
# Dose-response, potency and efficacy

In a cell or animal, increasing drug dose produces a graded biological response
that, plotted against the **logarithm** of concentration, traces a sigmoidal
curve. Two quantities summarise it: **potency**, the concentration giving
half-maximal effect ($EC_{50}$ for agonists, $IC_{50}$ for inhibitors), and
**efficacy**, the maximal achievable response ($E_{max}$).

The standard model is the **Hill equation**,
$$E = \frac{E_{max}\,[\mathrm{D}]^{n}}{EC_{50}^{n} + [\mathrm{D}]^{n}},$$
where the **Hill coefficient** $n$ reflects cooperativity (steepness). A drug
can be highly potent (low $EC_{50}$) yet have low efficacy — a **partial
agonist**. **Antagonists** bind but produce no response, shifting agonist
curves rightward.

```mermaid
flowchart LR
  D["Dose (log scale)"] --> R["Response"]
  R --> P["Potency = EC50"]
  R --> E["Efficacy = Emax"]
  R --> H["Steepness = Hill n"]
```

On a log-concentration axis the response is the familiar S-curve, half-maximal
at the $EC_{50}$:

```plot
{"title": "Sigmoidal dose-response (log concentration)", "xLabel": "log[dose]", "yLabel": "response (fraction of Emax)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "EC50 at midpoint", "color": "#16a34a"}]}
```

**Next:** what chemical features make a molecule drug-like.
