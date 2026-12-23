
# Biofilms, persistence and tolerance

Most microbes in nature and disease live not as free **planktonic** cells but in
**biofilms** — surface-attached communities encased in a self-produced
**extracellular polymeric substance (EPS)** of polysaccharide, protein and
extracellular DNA. Biofilms foul catheters, implants and pipes.

```mermaid
flowchart LR
  ATT["Reversible attachment"] --> IRR["Irreversible adhesion"]
  IRR --> MAT["Matrix (EPS) production"]
  MAT --> MAT2["Maturation, 3D architecture"]
  MAT2 --> DISP["Dispersal -> new sites"]
```

Biofilms are dramatically harder to eradicate — often 100-1000x more tolerant
to antibiotics. The reasons differ from genetic **resistance**: the matrix
slows drug penetration, deep cells are nutrient-starved and slow-growing (many
antibiotics need active growth), and a sub-population of dormant **persister
cells** survives lethal doses without any resistance mutation. After treatment,
persisters regrow, giving the **biphasic kill curve** — a fast initial kill,
then a tolerant plateau:

```plot
{"title": "Biphasic kill: bulk vs persisters", "xLabel": "antibiotic exposure (relative)", "yLabel": "surviving fraction", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-2*x)", "label": "bulk population", "color": "#dc2626"}, {"expr": "0.05+0.0*x", "label": "persister plateau", "color": "#2563eb"}]}
```

**Tolerance** (survive longer at the same MIC) and **persistence** (a dormant
subpopulation) are distinct from resistance and increasingly recognised as
drivers of chronic, relapsing infection. Anti-biofilm strategies target the
matrix, quorum sensing, or persister metabolism.

**Next:** computational and AI methods in microbiology.
