
# Consensus scoring and rescoring

No single scoring function is reliably best across targets, so practitioners
combine them. **Consensus scoring** runs several functions and merges their verdicts
— by rank, by vote, or by averaging normalised scores. The intuition: independent
errors partly cancel, and a compound ranked highly by *several* functions is a
safer bet.

```mermaid
flowchart LR
  POSES["Docked poses"] --> S1["Score A"]
  POSES --> S2["Score B"]
  POSES --> S3["Score C"]
  S1 --> CONS["Consensus:\nrank/vote/average"]
  S2 --> CONS
  S3 --> CONS
  CONS --> SHORT["Refined shortlist"]
```

**Rescoring** instead re-evaluates poses with a *more expensive, more accurate*
method than the fast docking score. The gold standard is **physics-based
free-energy** estimation: **MM/PBSA** and **MM/GBSA** add implicit-solvent terms to
a molecular-mechanics energy, while rigorous **FEP** (free-energy perturbation) and
**thermodynamic integration** compute relative binding free energies via alchemical
transformations along a coupling parameter $\lambda$.

```plot
{"title": "Accuracy vs cost across scoring tiers", "xLabel": "method cost (log scale)", "yLabel": "ranking accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "docking -> MMGBSA -> FEP", "color": "#2563eb"}]}
```

The usual pipeline is a **funnel**: fast docking on the whole library, MM/GBSA
rescoring on the top thousands, and FEP on the final tens — spending accuracy where
it matters most.

**Next:** machine-learning and deep-learning scoring.
