# Preliminary and primary treatment

The first units protect the plant and remove the easy solids **before**
any biology. Two stages:

**Preliminary treatment** removes coarse and inorganic material that would
clog or wear equipment:

- **Bar screens (gradeamento)** - metal bars catch rags, plastics and
  debris. Spacing sets what passes: coarse (40 to 100 mm) down to fine
  (< 10 mm).
- **Grit chambers (desarenador)** - slow the flow so dense sand and grit
  settle out but lighter organics stay suspended. The classic design
  targets a horizontal velocity around **0.3 m/s**.

**Primary treatment** is **plain sedimentation** in a primary settling
tank: gravity pulls settleable solids down to form **primary sludge**,
while floating grease is skimmed off the top. No biology yet - just
physics.

A primary settler is sized by its **surface overloading rate** (surface
hydraulic loading), the flow divided by the tank surface area:

```text
Design example - primary settling tank

Given:  Q = 3,200 m3/day
Target surface loading (domestic): q_A = 40 m3 per m2 per day

Required surface area:
  A = Q / q_A = 3,200 / 40 = 80 m2

If circular:  A = pi/4 x D^2
  D = sqrt(4A / pi) = sqrt(4 x 80 / 3.1416)
    = sqrt(101.9) = about 10.1 m diameter

Expected removals in primary treatment:
  BOD:  25 to 40 percent
  TSS:  50 to 65 percent
```

```mermaid
graph LR
    RAW["Raw sewage"] --> SCR["Bar screen removes debris"]
    SCR --> GRIT["Grit chamber removes sand"]
    GRIT --> PST["Primary settler"]
    PST --> PSL["Primary sludge to handling"]
    PST --> EFF["Settled sewage to biology"]
```

Remember: preliminary and primary steps are cheap physical processes that
strip out grit and settleable solids, cutting the load and protecting the
biological stage that follows.
