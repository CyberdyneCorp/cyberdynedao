
# Gene regulation: operons and transcription factors

Cells control **which** genes are expressed and **how much**. In bacteria, the
classic **lac operon** bundles co-regulated genes under one promoter. A
**repressor** blocks transcription unless lactose (allolactose) inactivates it
(**negative control**); the **CAP-cAMP** complex boosts transcription when
glucose is scarce (**positive control**) — together a logic gate for nutrient
sensing.

```mermaid
flowchart LR
  GLUC["Low glucose -> high cAMP"] --> CAP["CAP-cAMP activates"]
  LAC["Lactose present"] --> REP["Repressor released from operator"]
  CAP --> ON["lac genes transcribed"]
  REP --> ON
```

In eukaryotes, regulation is combinatorial: **transcription factors** bind
**enhancers** and **silencers** that can act over long distances via DNA looping
to the promoter and **Mediator** complex. **Cooperative** TF binding makes
expression **switch-like** — a steep sigmoid in output versus activator
concentration, described by a high **Hill coefficient**:

```plot
{"title": "Cooperative (switch-like) gene activation", "xLabel": "activator concentration (relative)", "yLabel": "expression (fraction max)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^4)", "label": "Hill, n=4", "color": "#2563eb"}]}
```

**Next:** regulation written above the sequence — epigenetics.
