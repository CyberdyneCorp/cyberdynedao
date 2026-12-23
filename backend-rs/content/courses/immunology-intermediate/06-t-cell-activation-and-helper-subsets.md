
# T-cell activation and helper subsets

Full T-cell activation needs **three signals**. **Signal 1**: the **T-cell
receptor (TCR)** engages peptide-MHC (with CD4 or CD8 as co-receptor).
**Signal 2**: **costimulation**, CD28 on the T cell binding B7 (CD80/86) on the
APC — without it the T cell becomes **anergic**. **Signal 3**: cytokines that
direct differentiation.

```mermaid
flowchart LR
  TCR["Signal 1: TCR-pMHC"] --> ACT["T-cell activation"]
  CD28["Signal 2: CD28-B7 costimulation"] --> ACT
  CYT["Signal 3: cytokine milieu"] --> ACT
  ACT --> IL2["IL-2 production, proliferation"]
  IL2 --> DIFF["Differentiate into effector subset"]
```

The cytokine milieu polarises naive **CD4+** cells into helper subsets:
**Th1** (IFN-γ; intracellular pathogens, activates macrophages), **Th2** (IL-4/5/13;
helminths, allergy), **Th17** (IL-17; extracellular bacteria/fungi), **Tfh**
(helps B cells in germinal centres), and **Treg** (FoxP3; suppression, tolerance).
**CD8+** cells become **cytotoxic T lymphocytes** that kill via perforin/granzyme
and Fas.

T-cell proliferation depends on **IL-2** in a saturating, dose-dependent way:

```plot
{"title": "T-cell proliferation vs IL-2", "xLabel": "IL-2 concentration (relative)", "yLabel": "proliferation (relative)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating IL-2 response", "color": "#2563eb"}]}
```

**Next:** the B-cell side and the germinal centre.
