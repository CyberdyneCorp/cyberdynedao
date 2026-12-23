
# Innate immunity: cells and barriers

**Innate immunity** is the rapid, evolutionarily ancient defence shared with
plants and insects. Its barriers are continuous: the **epithelium** is a
tight-junction wall, **mucus** traps microbes, **antimicrobial peptides**
(defensins, cathelicidins) puncture membranes, and **commensal flora** crowd out
invaders.

Behind the barrier wait the **innate leukocytes**, all derived from a common
**myeloid progenitor**:

```mermaid
flowchart TB
  HSC["Hematopoietic stem cell"] --> MYE["Myeloid progenitor"]
  MYE --> NEU["Neutrophil: first responder, phagocyte"]
  MYE --> MAC["Macrophage / monocyte: phagocyte, APC"]
  MYE --> DC["Dendritic cell: antigen presentation"]
  MYE --> MAST["Mast cell / basophil / eosinophil"]
  HSC --> LYM["Lymphoid progenitor"]
  LYM --> NK["NK cell: kills stressed cells"]
```

**Phagocytes** (neutrophils, macrophages) engulf microbes into a **phagosome**
that fuses with lysosomes; the **NADPH oxidase** respiratory burst floods it with
reactive oxygen species. **Natural killer (NK) cells** kill virus-infected and
tumour cells that have lowered their MHC-I ("missing-self").

Neutrophils dominate early because they are abundant and short-lived; their
numbers at a wound site spike then decay as the insult clears:

```plot
{"title": "Neutrophil recruitment then resolution", "xLabel": "hours after injury", "yLabel": "relative cell density", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "resolution phase", "color": "#dc2626"}]}
```

**Next:** how innate cells *recognise* a pathogen.
