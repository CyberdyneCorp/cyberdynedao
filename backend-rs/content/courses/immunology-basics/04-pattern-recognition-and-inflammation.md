
# Pattern recognition and inflammation

Innate cells recognise classes of microbes, not individual antigens, using
**pattern recognition receptors (PRRs)** that bind conserved
**pathogen-associated molecular patterns (PAMPs)** — molecules microbes cannot
easily discard, such as bacterial **LPS**, flagellin, peptidoglycan, and viral
double-stranded RNA. Damaged self releases **DAMPs** (e.g. ATP, HMGB1).

The best-known PRRs are the **Toll-like receptors (TLRs)**. TLR4 senses LPS;
TLR3 senses dsRNA; TLR9 senses unmethylated CpG DNA. Engagement signals through
adaptors (MyD88, TRIF) to activate **NF-κB**, driving transcription of
inflammatory cytokines.

```mermaid
flowchart LR
  PAMP["PAMP (e.g. LPS)"] --> TLR["TLR4 receptor"]
  TLR --> MYD["MyD88 adaptor"]
  MYD --> NFKB["NF-kB activation"]
  NFKB --> CYT["TNF, IL-1, IL-6, chemokines"]
  CYT --> INF["Inflammation: redness, heat, swelling, pain"]
```

The result is **inflammation**: vasodilation, increased vascular permeability and
**chemotaxis** of leukocytes toward the chemokine gradient. Cytokine
concentration rises with infection load in a saturating fashion, so the signal
is sensitive at low doses and plateaus at high ones:

```plot
{"title": "Cytokine output vs pathogen signal", "xLabel": "PAMP concentration (relative)", "yLabel": "cytokine output", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating response", "color": "#16a34a"}]}
```

**Next:** the complement system, the soluble arm of innate defence.
