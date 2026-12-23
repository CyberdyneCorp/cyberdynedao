
# The complement cascade

**Complement** is a system of ~30 plasma proteins, made mainly by the liver,
that "complements" antibody and phagocyte action. It is a **proteolytic
cascade**: each component cleaves and activates the next, amplifying the signal.

Three pathways converge on cleaving **C3** into **C3a** and **C3b**:

```mermaid
flowchart TB
  CLAS["Classical: antibody-antigen (C1q)"] --> C3["C3 convertase cleaves C3"]
  LECT["Lectin: MBL binds microbial sugars"] --> C3
  ALT["Alternative: spontaneous C3 hydrolysis on microbe"] --> C3
  C3 --> C3B["C3b: opsonization"]
  C3 --> C3A["C3a / C5a: anaphylatoxins, chemotaxis"]
  C3B --> MAC["C5-C9: Membrane Attack Complex"]
```

Complement delivers three effector functions: **opsonisation** (C3b coats
microbes for phagocytosis), **inflammation** (C3a/C5a recruit and activate
leukocytes), and **lysis** (the C5b–C9 **membrane attack complex** punches pores
in the target membrane).

Because the cascade is enzymatic, a few activated molecules generate many
products — amplification grows steeply with the number of cleavage steps:

```plot
{"title": "Cascade amplification", "xLabel": "cleavage step", "yLabel": "active molecules (relative)", "xRange": [0, 8], "yRange": [0, 20], "grid": true, "functions": [{"expr": "exp(0.35*x)", "label": "amplification", "color": "#2563eb"}]}
```

Host cells are protected by regulators (CD55, CD59) that the membrane attack
complex of complement cannot overcome on self.

**Next:** how adaptive immunity adds exquisite specificity.
