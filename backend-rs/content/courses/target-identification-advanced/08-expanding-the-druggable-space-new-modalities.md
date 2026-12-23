
# Expanding the druggable space: new modalities

Roughly 80% of the proteome is "undruggable" by classical occupancy-based small
molecules — transcription factors, scaffolding proteins and most protein–protein
interfaces lack deep pockets. New modalities reframe what counts as a target.

**Targeted protein degradation** — **PROTACs** and **molecular glues** — recruits
an E3 ubiquitin ligase to mark a target for destruction. Crucially it needs only
a *binding* handle, not an active-site inhibitor, and is **catalytic** (event-
driven): one degrader molecule can destroy many copies of the target, so deep
target knockdown is possible at low occupancy. Other expansions include
**RNA-targeting** small molecules, **antisense/siRNA**, **covalent** chemistry
(e.g. KRAS-G12C), and **allosteric** sites.

```mermaid
flowchart LR
  TGT["Target protein"] --> PRO["PROTAC binds target + E3"]
  E3["E3 ubiquitin ligase"] --> PRO
  PRO --> UBQ["Polyubiquitination"]
  UBQ --> DEG["Proteasomal degradation"]
  DEG --> RECYC["Degrader released -> next target (catalytic)"]
```

The degradation modality follows **event-driven** rather than occupancy-driven
pharmacology. Because the degrader is recycled, sustained low concentrations
drive deep, durable target loss; effective knockdown saturates well below the
levels a stoichiometric inhibitor would require.

```plot
{"title": "Catalytic degradation: deep knockdown at low concentration", "xLabel": "degrader concentration (relative)", "yLabel": "fraction of target degraded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+0.5)", "label": "degradation", "color": "#16a34a"}]}
```

**Next:** validating and de-risking the chosen target.
