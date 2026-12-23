
# Adaptive immunity and clonal selection

**Adaptive immunity** is carried by **lymphocytes**: **B cells** (antibodies,
humoral immunity) and **T cells** (cell-mediated immunity). Each lymphocyte
expresses a single, randomly generated **antigen receptor** with one specificity,
created by **V(D)J recombination** that shuffles gene segments to build a
repertoire of ~10^11 distinct receptors.

The organising principle is **clonal selection** (Burnet): an antigen *selects*
the rare pre-existing lymphocytes whose receptor fits it, and those clones
**proliferate and differentiate** into effector and memory cells.

```mermaid
flowchart LR
  REP["Diverse naive repertoire"] --> ANT["Antigen enters"]
  ANT --> SEL["Selects matching clone"]
  SEL --> EXP["Clonal expansion"]
  EXP --> EFF["Effector cells: clear antigen"]
  EXP --> MEM["Memory cells: faster recall"]
```

Two consequences define adaptive immunity. **Specificity**: each clone responds
only to its antigen. **Memory**: surviving memory clones make the secondary
response faster and stronger. The secondary antibody response far exceeds the
primary at the same time point:

```plot
{"title": "Primary vs secondary antibody response", "xLabel": "days after exposure", "yLabel": "antibody titer (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "antibody rise (sigmoidal)", "color": "#dc2626"}]}
```

**Self-tolerance** — failing to react to self — is enforced during lymphocyte
development; its breakdown causes autoimmunity (covered in Advanced).

**Next:** test your grasp of the innate and adaptive fundamentals.
