
# Protein trafficking and quality control

A protein's **address** is encoded in its sequence. **Signal sequences** and
**signal patches** route nascent and folded proteins to the right destination.
Secretory and membrane proteins are recognised co-translationally by the
**signal recognition particle (SRP)**, which docks the ribosome on the ER
translocon (Sec61) so the chain threads into the ER lumen.

```mermaid
flowchart LR
  RIB["Ribosome + signal peptide"] --> SRP["SRP binds, pauses"]
  SRP --> TRANS["Sec61 translocon (ER)"]
  TRANS --> FOLD["Folding + N-glycosylation"]
  FOLD --> GOLGI["Golgi sorting"]
  GOLGI --> DEST["PM / secretion / lysosome"]
```

In the ER, **chaperones** (BiP, calnexin/calreticulin) assist folding and
**glycosylation** tags proteins; lysosomal enzymes get a mannose-6-phosphate
tag. Misfolded proteins trigger the **unfolded protein response (UPR)** and, if
unresolved, **ER-associated degradation (ERAD)** retro-translocates them for
ubiquitin–proteasome destruction.

The fraction of correctly folded protein rises with available chaperone
capacity and saturates as folding intermediates are captured — a binding-like
curve:

```plot
{"title": "Folding yield vs chaperone capacity", "xLabel": "chaperone availability (relative)", "yLabel": "fraction correctly folded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "folding yield", "color": "#2563eb"}]}
```

**Next:** test the quantitative core.
