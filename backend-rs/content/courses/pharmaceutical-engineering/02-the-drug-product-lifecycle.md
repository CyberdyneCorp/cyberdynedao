# The drug product lifecycle

A medicine passes through a long, regulated lifecycle before it reaches a
pharmacy shelf, and engineering shows up at every stage. Understanding the
whole arc tells you *why* a manufacturing decision made in early
development constrains commercial supply years later.

The major stages:

- **Discovery** - a candidate molecule is identified and shown to hit a
  biological target. Chemists make milligrams.
- **Preclinical** - safety and pharmacology in cells and animals; the
  first real synthesis route is developed.
- **Clinical (Phase 1/2/3)** - dosing in humans, from a few volunteers to
  thousands of patients. Manufacturing must scale from grams to kilograms,
  under GMP, while the process is still changing.
- **Registration** - the dossier (in the **ICH Common Technical Document**
  format) is filed. Module 3 describes the whole manufacturing process and
  controls; this is where the **regulatory filing locks the process**.
- **Commercial manufacturing** - routine production, release testing,
  batch after batch, held to the filed process for the product's life.
- **Lifecycle management** - post-approval changes, tech transfer to new
  sites, and eventual withdrawal.

The engineering tension is **scale-up**: a route that works in a 1 L
round-bottom flask may be unsafe or impossible in a 6000 L reactor
(heat removal, mixing, filtration times all change with scale). Decisions
must anticipate the commercial scale early.

```mermaid
graph LR
    DISC["Discovery"] --> PRE["Preclinical"]
    PRE --> CLIN["Clinical trials"]
    CLIN --> REG["Registration filing"]
    REG --> COMM["Commercial manufacturing"]
    COMM --> LCM["Lifecycle management"]
```

A tablet has two halves that run in parallel and converge: the **drug
substance** (the API - the active molecule) and the **drug product** (the
final dosage form - tablet, capsule, injection) that carries it.

```text
Cost and risk grow through the lifecycle (illustrative):

Stage           Typical scale        Attrition risk    GMP required
Discovery       milligrams           very high         no
Preclinical     grams                high              no
Phase 1         100s of grams        high              yes
Phase 3         kilograms            moderate           yes
Commercial      100s of kilograms    low               yes
```

Remember: manufacturing decisions are cheap to change early and expensive
to change once the process is filed - design for the commercial scale from
the start.
