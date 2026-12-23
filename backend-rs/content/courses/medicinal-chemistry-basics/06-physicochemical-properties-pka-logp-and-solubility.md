
# Physicochemical properties: pKa, logP and solubility

Three properties dominate a drug's *developability*:

- **pKa** sets the ionization state at a given pH. The Henderson–Hasselbalch
  relation, $\mathrm{pH} = \mathrm{p}K_a + \log_{10}\frac{[\text{A}^-]}{[\text{HA}]}$,
  predicts charge in the stomach (pH ~ 1.5), blood (pH ~ 7.4) and lysosomes. Most
  oral drugs are weak acids or bases so a neutral fraction can cross membranes.
- **logP / logD** quantify lipophilicity. **logP** is the octanol/water partition
  of the neutral species; **logD** is the *distribution* of all species at a given
  pH and is what matters for ionizable drugs in vivo.
- **Aqueous solubility** governs dissolution and dose. It typically *falls* as
  lipophilicity rises, the central tension of optimization.

The pH-partition hypothesis says only the neutral form permeates well, so
absorption is highest where the drug is least ionized. For a weak acid, the
neutral (absorbable) fraction decays as pH climbs above its pKa:

```plot
{"title": "Neutral (absorbable) fraction of a weak acid vs pH (pKa ~ 4)", "xLabel": "pH", "yLabel": "fraction neutral (HA)", "xRange": [1, 9], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp((x-4)))", "label": "neutral HA fraction", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  PC["Physicochemistry"] --> PKA["pKa: ionization vs pH"]
  PC --> LOGD["logD: lipophilicity in vivo"]
  PC --> SOL["solubility: dose & dissolution"]
  PKA --> ABS["Absorption (neutral form crosses)"]
  LOGD --> ABS
  SOL --> ABS
```

**Next:** how a drug actually grips its biological target.
