
# DNA replication overview

Before a cell divides it must copy its genome. Replication is
**semiconservative** (proved by **Meselson and Stahl**): each daughter duplex
keeps one parental strand as a template and gains one new strand. Synthesis
starts at **origins of replication** and proceeds bidirectionally at
**replication forks**.

```mermaid
flowchart LR
  ORI["Origin"] --> HEL["Helicase unwinds duplex"]
  HEL --> PRIM["Primase lays RNA primers"]
  PRIM --> POL["DNA polymerase extends 5' -> 3'"]
  POL --> LEAD["Leading strand (continuous)"]
  POL --> LAG["Lagging strand (Okazaki fragments)"]
  LAG --> LIG["Ligase seals nicks"]
```

**DNA polymerase** adds nucleotides only in the **5' -> 3'** direction, so the
two antiparallel strands are made differently: the **leading strand** is
continuous, while the **lagging strand** is built in short **Okazaki fragments**
later joined by **DNA ligase**. Polymerase **proofreading** (3'->5' exonuclease)
keeps the error rate extremely low.

Replication is fast and roughly constant-rate, so the amount of newly synthesised
DNA grows nearly linearly with time once forks are running:

```plot
{"title": "DNA synthesized during replication", "xLabel": "time (relative)", "yLabel": "DNA copied (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "near-linear synthesis", "color": "#2563eb"}]}
```

**Next:** turning genes into RNA.
