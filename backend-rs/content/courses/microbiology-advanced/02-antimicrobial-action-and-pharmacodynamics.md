
# Antimicrobial action and pharmacodynamics

Antibiotics exploit targets present in microbes but absent (or different) in
us — **selective toxicity**. Major classes attack distinct processes:

| Target | Class (example) | Effect |
|--------|-----------------|--------|
| Cell wall | beta-lactams, vancomycin | bactericidal |
| 30S ribosome | aminoglycosides, tetracyclines | varies |
| 50S ribosome | macrolides, chloramphenicol | bacteriostatic |
| DNA gyrase | fluoroquinolones | bactericidal |
| Folate synthesis | sulfonamides, trimethoprim | bacteriostatic |

```mermaid
flowchart LR
  AB["Antibiotic"] --> WALL["Wall synthesis (beta-lactams)"]
  AB --> PROT["Protein synthesis (ribosome)"]
  AB --> DNA["DNA replication (quinolones)"]
  AB --> FOL["Folate pathway (sulfa)"]
```

Potency is summarised by the **minimum inhibitory concentration (MIC)** — the
lowest drug concentration that prevents visible growth. **Pharmacodynamics**
asks how killing depends on concentration: beta-lactams are
**time-dependent** (kill scales with time above MIC), while aminoglycosides and
fluoroquinolones are **concentration-dependent** (higher peaks kill faster).

Bacterial killing rate rises steeply with drug concentration around the MIC
then saturates at a maximum kill rate — a sigmoidal pharmacodynamic (Emax)
curve:

```plot
{"title": "Kill rate vs drug concentration (relative to MIC)", "xLabel": "concentration / MIC", "yLabel": "kill rate (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(2/x)^2)", "label": "Emax pharmacodynamics", "color": "#dc2626"}]}
```

The **mutant prevention concentration** sits above the MIC, where even
single-step resistant mutants cannot grow — dosing strategy aims to stay there.

**Next:** how resistance arises and spreads.
