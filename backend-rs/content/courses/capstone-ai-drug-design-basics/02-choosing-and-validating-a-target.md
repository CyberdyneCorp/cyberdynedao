# Choosing and validating a target

A drug acts on a **target** — most often a protein whose activity drives a
disease. **Target validation** asks two questions: does modulating this target
change the disease (causality), and can a small molecule actually bind it
(**druggability**)?

Evidence for causality comes from genetics (loss-of-function variants),
knockdown/knockout studies, and known biology. Druggability is judged from the
structure: does the protein have a well-defined, enclosed **binding pocket**
with the right size and hydrophobicity? Enzymes (kinases, proteases) and
receptors are classically tractable; flat protein-protein interfaces are hard.

```mermaid
flowchart TB
  T[Candidate target] --> C{Causal in disease?}
  C -->|genetics, knockouts| D{Druggable pocket?}
  D -->|structure, pocket detection| V[Validated target]
  C -->|weak evidence| R[Reject]
  D -->|flat, shallow| R
```

A capstone target should have public data: known ligands in **ChEMBL**, a
structure (experimental or AlphaFold) in the **PDB**, and a defensible disease
link. Picking a heavily studied target makes data assembly tractable and lets
you benchmark against the literature.

**Next:** finding the data that will train every later model.
