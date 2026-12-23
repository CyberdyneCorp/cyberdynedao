
# The immune response

Host defence has two arms. **Innate immunity** is fast and germline-encoded:
barriers, complement, phagocytes (neutrophils, macrophages) and pattern-
recognition receptors (TLRs) that detect conserved microbial motifs and launch
inflammation. **Adaptive immunity** is slower but specific and remembering:
**B cells** make antibodies (humoral) and **T cells** (helper CD4⁺, cytotoxic
CD8⁺) coordinate and kill, all selected clonally from a vast receptor
repertoire.

A hallmark is **immunological memory**: a second exposure yields a faster,
larger, higher-affinity antibody response — the basis of **vaccination**.
Antibody titre during a primary response rises roughly **exponentially** as
clones proliferate before plateauing and contracting. Dysregulation produces
autoimmunity, allergy or immunodeficiency.

```mermaid
flowchart LR
  Pathogen --> Innate[Innate: phagocytes, complement, TLRs]
  Innate --> APC[Antigen presentation]
  APC --> T[T cells CD4/CD8]
  APC --> Bc[B cells -> antibodies]
  T --> Mem[Memory cells]
  Bc --> Mem
```

```plot
{"title": "Antibody titre rise during a primary response", "xLabel": "days post exposure", "yLabel": "antibody titre (relative)", "xRange": [0,10], "yRange": [0,20], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "clonal expansion phase", "color": "#16a34a"}]}
```

**Next:** receptor pharmacology and dose–response.
