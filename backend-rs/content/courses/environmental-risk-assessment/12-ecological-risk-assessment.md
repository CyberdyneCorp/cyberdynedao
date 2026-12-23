# Ecological risk assessment

**Ecological risk assessment (ERA)** asks the same questions as human
health assessment but for non-human receptors - populations, communities
and ecosystems. The valued attributes to protect (fish populations,
pollinators, water quality) are called **assessment endpoints**, and the
measurable proxies for them are **measurement endpoints**.

ERA follows a parallel structure: **problem formulation** (what to
protect and the conceptual model), **analysis** (characterizing exposure
and effects), and **risk characterization**. Effects data come from
ecotoxicology tests reported as an **LC50** (concentration lethal to 50
percent of test organisms), **EC50** (effect concentration), or **NOEC**
(no observed effect concentration).

The screening-level metric mirrors the hazard quotient - the **Risk
Quotient (RQ)**:

```text
RQ = PEC / PNEC

PEC  = predicted (or measured) environmental concentration
PNEC = predicted no-effect concentration
     = toxicity endpoint / assessment factor

RQ <= 1 : acceptable at screening level
RQ >  1 : potential ecological risk - refine or manage

Example (a pesticide in a stream):
  LC50 (fish) = 1.2 mg per L
  assessment factor = 1000 (lab-to-field extrapolation)
  PNEC = 1.2 / 1000 = 0.0012 mg per L
  PEC  = 0.003 mg per L (modeled runoff)
  RQ   = 0.003 / 0.0012 = 2.5   (> 1 - risk indicated)
```

Because a single number hides variability, higher-tier ERA uses the
**Species Sensitivity Distribution (SSD)**: fit a distribution to many
species' toxicity values and read off the **HC5**, the concentration
protective of 95 percent of species. It is more realistic than protecting
only the average or a single test species.

```mermaid
graph TD
    PF["Problem formulation endpoints"] --> EXP["Exposure PEC"]
    PF --> EFF["Effects PNEC from tests"]
    EXP --> RQ["Risk quotient PEC over PNEC"]
    EFF --> RQ
    RQ --> CHAR["Ecological risk characterization"]
    CHAR --> MANAGE["Manage or refine with SSD"]
```

ERA also weighs **bioaccumulation and biomagnification** (from the
toxicology lesson) because top predators integrate exposure across the
food web, and it considers **community-level** effects (diversity,
function) that no single-species test captures. In Brazil, CONAMA
resolutions on water quality set class-based limits that function as
protective concentrations for aquatic life.

Remember: ERA protects populations and ecosystems, not individuals. The
screening metric is RQ = PEC / PNEC, and the SSD-derived HC5 gives a more
realistic, community-protective benchmark.
