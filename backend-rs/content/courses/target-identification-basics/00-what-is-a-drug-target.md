
# What is a drug target?

A **drug target** is a biomolecule — usually a protein — whose activity a drug
modulates to change the course of a disease. Most marketed small molecules and
biologics act on a few thousand human proteins: enzymes, receptors, ion
channels, transporters and a smaller set of protein–protein interfaces. The
guiding idea is **causality**: a good target sits *upstream* in the chain of
events that produces the disease phenotype, so perturbing it shifts the
phenotype in a therapeutic direction.

**Target identification** is the computational and experimental process of
proposing such a biomolecule and assembling evidence that it is both
*disease-relevant* (modulating it should help patients) and *tractable* (we can
actually make a molecule that engages it). These two axes — biology and
druggability — run through the whole field.

```mermaid
flowchart LR
  DIS["Disease biology"] --> HYP["Target hypothesis"]
  HYP --> EVID["Evidence: omics, genetics, networks"]
  EVID --> DRUG["Druggability & tractability"]
  DRUG --> VAL["Validation"]
  VAL --> LEAD["Hit / lead discovery"]
```

A drug rarely fully abolishes its target. Engagement is graded and saturable:
as drug concentration rises, target occupancy follows a binding curve, and only
*sufficient* occupancy yields a clinical effect. That saturating relationship is
the quantitative backbone of everything downstream.

```plot
{"title": "Target occupancy vs drug concentration", "xLabel": "drug concentration (relative)", "yLabel": "fraction of target bound", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy", "color": "#2563eb"}]}
```

**Next:** how disease biology turns into a target hypothesis.
