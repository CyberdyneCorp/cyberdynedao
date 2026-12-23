# Preclinical studies: efficacy, safety and toxicology

Before a candidate reaches a human, **preclinical** research must show it is
likely to work and unlikely to cause unacceptable harm. This happens *in vitro*
(cells, biochemical assays) and *in vivo* (animal models), under
**Good Laboratory Practice (GLP)** for the safety-critical studies.

Key questions answered here: Does the molecule produce the intended effect in a
disease model (**proof of mechanism / efficacy**)? What does the body do to it —
its **pharmacokinetics (PK)**: absorption, distribution, metabolism, excretion?
And what does it do to the body at high doses — **toxicology**, including
single- and repeat-dose studies, **genotoxicity**, and effects on organs?

```mermaid
flowchart LR
  C[Lead candidate] --> V[In vitro assays]
  C --> A[Animal PK]
  C --> Tox[GLP toxicology]
  V --> IND[IND-enabling package]
  A --> IND
  Tox --> IND
  IND --> FIH[First-in-human dose]
```

These data are assembled into a regulatory submission — an **IND**
(Investigational New Drug) in the US or a **CTA** (Clinical Trial Application)
in Europe — that justifies a safe **starting dose** in humans, usually derived
from the **NOAEL** (No Observed Adverse Effect Level) in the most sensitive
animal species with a generous safety margin.

**Next:** the three phases of human trials.
