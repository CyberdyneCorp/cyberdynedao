
# The machine design process

**Machine design** turns a functional need into a manufacturable set of
components that carry their loads safely, cheaply and for long enough.
It is **iterative**: you rarely get geometry, material and tolerances right on
the first pass. The classic Shigley loop is recognise the need, define the
problem, synthesise a concept, **analyse** (statics, stress, deflection),
**evaluate** against requirements, then iterate and finally document.

Two threads run through every loop: **failure prevention** (will it break, yield,
buckle, wear out or vibrate?) and **economics** (mass, material cost,
manufacturability). Good designers cycle quickly between rough hand calculations
and detailed analysis, tightening the design as confidence grows.

```mermaid
flowchart LR
  N["Recognise need"] --> P["Define problem & specs"]
  P --> C["Synthesise concept"]
  C --> A["Analyse: stress, deflection, life"]
  A --> E["Evaluate vs requirements"]
  E -->|"not OK"| C
  E -->|"OK"| D["Detail & document"]
```

A design *spec* fixes the targets: loads, environment, life (e.g. $10^7$
cycles), allowable deflection, cost and mass budgets. Everything downstream is
measured against it. Standards (ISO, ASME, AGMA, DIN) encode hard-won practice so
you do not reinvent safe proportions for every bolt, gear or shaft.

**Next:** the loads and the static stresses they create.
