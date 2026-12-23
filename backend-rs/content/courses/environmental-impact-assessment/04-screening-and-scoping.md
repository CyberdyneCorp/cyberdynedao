# Screening and scoping

Not every project needs a full EIA, and no EIA can study *everything*. The
first two stages solve exactly those two problems.

**Screening** asks: *does this project require a full EIA at all?* CONAMA
Resolution **01/1986** lists activity types that always require EIA/RIMA -
highways, railways, ports, airports, dams, large industrial plants,
mining, landfills. Two common screening approaches:

- **List-based (positive list)** - if the activity type and size cross a
  legal threshold, EIA is mandatory. Simple and predictable.
- **Case-by-case** - a preliminary check of location sensitivity and
  likely impact magnitude decides. Flexible but needs judgment.

Projects below the thresholds may need only a **simplified study** (in
Brazil, a RAS or PCA) rather than a full EIA/RIMA.

**Scoping** then asks: *given that we need an EIA, what should it focus
on?* Its job is to identify the **significant issues** and the **spatial
and temporal boundaries** of study, and to exclude the trivial - so effort
goes where impacts matter. Scoping defines the **area of influence**:

- **Direct area of influence (ADA/AID)** - where impacts are felt directly.
- **Indirect area of influence (AII)** - the wider zone of secondary effects.

A scoping checklist keeps the study bounded:

```text
SCOPING CHECKLIST (highway segment)
[x] Valued components: surface water, native vegetation, fauna corridors,
    air quality, noise, affected communities
[x] Spatial boundary: 500 m each side (direct), sub-basin (indirect)
[x] Temporal boundary: 24-month construction + 20-year operation
[x] Key concerns flagged: river crossing, protected-area edge, resettlement
[ ] Excluded as non-significant: distant landscape views, minor traffic
    signage
[x] Baseline data needed: 12 months of water quality, one wet + one dry season
```

```mermaid
graph TD
    PROJ["Proposed project"] --> Q1{"On mandatory EIA list"}
    Q1 -->|"yes"| FULL["Full EIA required"]
    Q1 -->|"no"| Q2{"Sensitive location or large scale"}
    Q2 -->|"yes"| CASE["Case by case study"]
    Q2 -->|"no"| SIMPLE["Simplified study"]
    FULL --> SCOPE["Scoping sets focus and boundaries"]
```

Remember: screening decides *whether*, scoping decides *what* - together
they keep the EIA proportionate and focused.
