
# Ligand efficiency and optimization metrics

Raw potency can mislead — you can always add greasy bulk to push affinity while
ruining drug-likeness. **Efficiency metrics** normalize potency by the cost of
achieving it, keeping molecules lean.

- **Ligand efficiency (LE):** binding energy per heavy atom,
  $\mathrm{LE} = \dfrac{\Delta G}{N_{\text{heavy}}} \approx \dfrac{-1.4\,\log
  \mathrm{IC}_{50}}{N_{\text{heavy}}}$ (kcal/mol per atom). A useful target is
  LE ≳ 0.3; fragments start high and you must *defend* LE as you grow them.
- **Lipophilic efficiency (LipE / LLE):** $\mathrm{LLE} = \mathrm{pIC}_{50} -
  \mathrm{logP}$, rewarding potency that does *not* come from lipophilicity;
  LLE ≳ 5 is a healthy lead.

These metrics fight **molecular obesity** — the drift to high MW and logP that
correlates with attrition. Because LE divides a slowly growing affinity by a
linearly growing atom count, naive "just add atoms" optimization causes LE to
*decline* as the molecule swells:

```plot
{"title": "Ligand efficiency tends to fall as molecules grow", "xLabel": "heavy-atom count", "yLabel": "ligand efficiency (relative)", "xRange": [10, 50], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "12/x", "label": "LE ~ dG / N", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  POT["Potency (pIC50, dG)"] --> LE["LE = dG / heavy atoms"]
  POT --> LLE["LLE = pIC50 - logP"]
  LE --> LEAN["Lean, drug-like leads"]
  LLE --> LEAN
```

**Next:** putting it together — the lead optimization cycle.
