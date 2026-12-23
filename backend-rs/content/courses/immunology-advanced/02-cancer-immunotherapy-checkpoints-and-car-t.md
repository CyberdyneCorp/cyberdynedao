
# Cancer immunotherapy: checkpoints and CAR-T

Tumours evade T cells by exploiting **inhibitory checkpoints**. **CTLA-4**
outcompetes CD28 for B7 during priming; **PD-1** on T cells, engaged by **PD-L1**
on tumour cells, shuts down the effector synapse. **Checkpoint-blockade
antibodies** (anti-CTLA-4 ipilimumab; anti-PD-1 nivolumab/pembrolizumab) release
the brakes — work recognised by the 2018 Nobel Prize (Allison, Honjo).

```mermaid
flowchart LR
  TUM["Tumor PD-L1"] --> PD1["PD-1 on T cell -> exhaustion"]
  PD1 --> BLOCK["Anti-PD-1 antibody blocks"]
  BLOCK --> REACT["T cell reactivated, kills tumor"]
  TCELL["Patient T cells"] --> ENG["Engineer CAR (scFv + CD3z + costim)"]
  ENG --> EXP["Expand ex vivo"]
  EXP --> INF["Infuse: CAR-T kills CD19+ tumor"]
```

**CAR-T therapy** re-engineers a patient's T cells with a **chimeric antigen
receptor** — an antibody **scFv** for tumour antigen (e.g. **CD19**) fused to
**CD3ζ** and costimulatory domains (4-1BB or CD28). Approved for B-cell
malignancies; risks include **cytokine release syndrome**. Response correlates
with tumour antigen density, saturating once enough target is present:

```plot
{"title": "CAR-T killing vs target antigen density", "xLabel": "antigen density (relative)", "yLabel": "cytotoxicity (relative)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating cytotoxicity", "color": "#16a34a"}]}
```

**Next:** vaccines that train immunity prophylactically.
