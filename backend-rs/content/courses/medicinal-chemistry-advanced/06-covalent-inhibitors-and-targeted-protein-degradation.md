
# Covalent inhibitors and targeted protein degradation

Two modern modalities break the reversible-binding mould.

**Covalent inhibitors** form a bond to the target, usually via a mild
**electrophilic warhead** (acrylamide, chloroacetamide) reacting with a pocket
cysteine. They give durable, near-irreversible inhibition (effect outlasts plasma
exposure) and high potency, but demand careful warhead tuning to avoid off-target
reactivity. Potency is governed by the two-step model: reversible recognition
($K_I$) then covalent capture ($k_{inact}$), summarized by $k_{inact}/K_I$.
Targeted covalent drugs include the BTK inhibitor ibrutinib and the KRAS^G12C
drug sotorasib.

**Targeted protein degradation (TPD)** is *event-driven* rather than
occupancy-driven. A **PROTAC** (proteolysis-targeting chimera) is a bifunctional
molecule: a target-binding ligand, a linker, and an **E3 ligase** recruiter
(e.g. cereblon, VHL). It forms a **ternary complex** that tags the target with
ubiquitin for proteasomal destruction — then releases and acts again
**catalytically**, so sub-stoichiometric, low-occupancy molecules can eliminate
the whole protein. **Molecular glues** (lenalidomide) do this without an obvious
linker.

PROTAC efficacy shows a **hook effect**: at high concentration the two ends
saturate separately and block productive ternary-complex formation, so degradation
*falls* — a bell-shaped curve:

```plot
{"title": "PROTAC ternary complex / degradation (hook effect)", "xLabel": "log [PROTAC]", "yLabel": "ternary complex (relative)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.4*(x-5)^2)", "label": "bell-shaped response", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  PRO["PROTAC: target ligand - linker - E3 binder"] --> TC["Ternary complex (target + E3)"]
  TC --> UBI["Ubiquitination"]
  UBI --> DEG["Proteasomal degradation"]
  DEG -->|"catalytic recycle"| PRO
```

**Next:** larger modalities that leave small-molecule space behind.
