
# Immune tolerance and autoimmunity

**Tolerance** is the active process of not attacking self. **Central tolerance**
deletes strongly self-reactive lymphocytes during development: in the thymus,
**AIRE**-driven expression of peripheral self-antigens enables **negative
selection** of T cells; self-reactive B cells in the marrow are deleted or edited.
**Peripheral tolerance** controls cells that escape: **anergy** (signal 1 without
2), suppression by **FoxP3+ Tregs**, and deletion.

```mermaid
flowchart TB
  CENT["Central tolerance"] --> NEG["Thymic negative selection (AIRE)"]
  CENT --> BCELL["B-cell deletion / receptor editing"]
  PERI["Peripheral tolerance"] --> ANER["Anergy: signal 1 without signal 2"]
  PERI --> TREG["Treg suppression (FoxP3, IL-10, TGF-b)"]
  PERI --> DEL["Peripheral deletion"]
  CENT --> BREAK["Breakdown -> autoimmunity"]
  PERI --> BREAK
```

When tolerance fails, **autoimmunity** results — type 1 diabetes (anti-islet
T cells), rheumatoid arthritis, multiple sclerosis, lupus (anti-nuclear
antibodies and immune complexes). Risk is shaped by **HLA alleles**, sex, and
environmental triggers including **molecular mimicry** (a microbial epitope
resembling self).

Self-reactive clones are normally rare; their frequency must stay below a
threshold for safety. The probability of clinical autoimmunity rises sharply once
autoreactive load crosses that threshold:

```plot
{"title": "Risk vs autoreactive clone burden", "xLabel": "autoreactive load (relative)", "yLabel": "P(clinical autoimmunity)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "threshold response", "color": "#dc2626"}]}
```

**Next:** turning these controls into cancer therapy.
