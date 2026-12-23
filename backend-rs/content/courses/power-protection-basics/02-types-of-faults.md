# Types of faults

Faults are short circuits between conductors or to ground. On a three-phase
system there are a handful of types, and they are not equally common.

- **Three-phase fault (3φ)** — all three phases shorted together. The most
  severe (highest current) but the **rarest** (~5%). It is *balanced*, so it can
  be analysed on a single phase.
- **Line-to-line (LL)** — two phases shorted, no ground. ~10%.
- **Single line-to-ground (LG)** — one phase to earth. By far the **most common**
  (~70–80%) and usually the least severe in current.
- **Double line-to-ground (LLG)** — two phases to earth. ~10%.

The LG, LL and LLG faults are **unbalanced** — the three phases no longer carry
equal, symmetric currents, which is why the Intermediate course introduces
*symmetrical components* to analyse them.

```mermaid
flowchart TB
  subgraph ThreePhase["three-phase system"]
    A["phase a"]
    B["phase b"]
    C["phase c"]
    G["ground"]
  end
  A -. "LG fault (~75%)" .-> G
  A -. "LL fault (~10%)" .-> B
  B -. "LLG fault (~10%)" .-> G
  A == "3-phase fault (~5%)" ==> B
  B ==> C
```

Faults can be **transient** (a lightning flashover that self-clears once the line
is de-energised) or **permanent** (a fallen tree). This distinction drives
**auto-reclosing**: open, wait, and re-close — if the fault was transient, service
is restored in under a second.

**Next:** how big the fault current actually gets.
