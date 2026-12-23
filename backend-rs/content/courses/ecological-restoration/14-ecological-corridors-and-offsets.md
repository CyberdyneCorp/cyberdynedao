# Ecological corridors and offsets

Restoration rarely happens on one isolated patch. At the landscape scale,
**connectivity** decides whether populations survive: isolated fragments
lose species over time, while **ecological corridors** link them, letting
plants and animals move, breed and recolonize. Island-biogeography and
metapopulation theory both say the same thing - bigger and better-connected
habitat holds more species.

Design ideas:

- **Corridors and stepping stones** - continuous strips (riparian
  corridors are natural ones) or a chain of small patches that animals hop
  between. Width matters: a wider corridor serves more species and resists
  edge effects.
- **Buffer zones and core areas** - protect a core, surround it with a
  buffer of compatible land use.
- **Edge effects** - long, thin patches are almost all edge (drier,
  windier, more invaded); compact shapes protect more interior habitat.

When development is unavoidable, the **mitigation hierarchy** governs the
response: **avoid**, then **minimize**, then **restore/rehabilitate**, and
only as a last resort **offset** the residual impact elsewhere. A
biodiversity **offset** aims for **no net loss** (ideally a net gain) of
biodiversity, and because restored habitat is riskier and lower-quality
than intact habitat, offsets use **multipliers** - you restore several
hectares to compensate for one lost.

```text
No-net-loss offset with a multiplier:

    offset_area = impact_area * multiplier

    multiplier reflects: time lag to maturity, restoration risk,
    and the quality gap between lost and restored habitat.

Worked example:
    A road clears 5 ha of mature forest.
    Restored habitat matures slowly and may fail -> multiplier = 3.
    offset_area = 5 * 3 = 15 ha to restore for no net loss.
```

The multiplier is not padding - it prices in the years of lost function
and the chance the restoration underperforms. Offsets are a *last* resort:
avoiding the impact is always ecologically cheaper than trying to rebuild
mature habitat.

```mermaid
graph TD
    FRAG["Isolated habitat fragments"] --> CORR["Corridors and stepping stones"]
    CORR --> CONN["Populations move and recolonize"]
    DEV["Unavoidable development"] --> AVOID["Avoid"]
    AVOID --> MIN["Minimize"]
    MIN --> REST["Restore on site"]
    REST --> OFF["Offset residual with multiplier"]
    OFF --> NNL["Aim for no net loss"]
```

Remember: connect habitat so populations persist, and follow the
mitigation hierarchy - avoid first, offset last, and size offsets with a
multiplier that honestly reflects risk and time lag.
