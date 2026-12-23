
# Prodrugs and soft drugs

A **prodrug** is an inactive (or less active) derivative that is converted *in
vivo* to the active drug, used to fix a delivery problem that the active molecule
cannot solve directly:

- **Solubility / dissolution** — phosphate esters (fosphenytoin) hydrolyzed by
  phosphatases.
- **Permeability** — esterify a polar acid (enalapril → enalaprilat) so it
  crosses membranes, then carboxylesterases unmask it.
- **Targeting** — capecitabine is activated to 5-FU preferentially in tumour
  tissue; antibody-directed and PSA-cleaved prodrugs localize action.

The reverse idea is the **soft drug**: an active molecule deliberately designed
with a metabolically labile group so it is *rapidly* deactivated after acting
(e.g. esmolol, remifentanil), giving short, controllable duration and low
systemic toxicity.

The active-drug concentration after a prodrug dose rises as the prodrug is
converted, then falls as the drug is cleared — a rise-and-fall profile set by the
two rate constants (here conversion faster than elimination):

```plot
{"title": "Active-drug concentration after a prodrug dose", "xLabel": "time (relative)", "yLabel": "active drug concentration", "xRange": [0, 12], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.3*x)-exp(-1.2*x)", "label": "rise then clearance", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  PD["Prodrug (inactive)"] -->|"enzymatic conversion"| AD["Active drug"]
  AD --> EFF["Therapeutic effect"]
  AD -->|"soft drug: fast deactivation"| OUT["Inactive metabolite"]
```

**Next:** building potency from tiny starting points — fragments and structure.
