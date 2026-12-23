# Special concretes - self-compacting, high-performance, fiber-reinforced

Ordinary concrete has limits; **special concretes** push specific properties far
beyond it, almost always enabled by admixtures and careful proportioning.

**Self-compacting concrete (SCC)** flows and consolidates under its own weight -
no vibration - filling congested reinforcement and complex forms while resisting
segregation. It needs high **fluidity** (high-range superplasticizer) balanced
with high **viscosity/cohesion** (more fines or a viscosity-modifying admixture).
Field acceptance uses the **slump-flow** test instead of a slump cone:

```text
Slump-flow test (SCC): lift the cone, measure the spread diameter.
    SF = average spread diameter (mm)
    SF1  550-650 mm   SF2  660-750 mm   SF3  760-850 mm
Also check T500 (time to reach 500 mm) for viscosity and the
J-ring for passing ability through rebar.
```

**High-performance / high-strength concrete (HPC)** targets very high strength
(often > 50 MPa, up to 100+ MPa) and/or very low permeability. The recipe: a
**very low w/c** (around 0.20-0.35), a strong superplasticizer, and **silica
fume** to fill the finest pores and strengthen the paste-aggregate interface.
Used in tall columns, long spans, and aggressive environments. **Ultra-high
performance concrete (UHPC)** goes further (> 120 MPa) with fine steel fibers.

**Fiber-reinforced concrete (FRC)** disperses short fibers (steel, glass,
polypropylene, natural) through the mix. Fibers do not make it much stronger;
they bridge cracks, so they add **post-crack toughness, ductility and crack
control** - key for slabs on grade, tunnel linings (shotcrete), and precast.

```mermaid
graph TD
    BASE["Beyond ordinary concrete"] --> SCC["Self compacting"]
    BASE --> HPC["High performance"]
    BASE --> FRC["Fiber reinforced"]
    SCC --> FLOW["Flows without vibration slump flow test"]
    HPC --> LOWWC["Very low w slash c plus silica fume"]
    HPC --> STR["Very high strength low permeability"]
    FRC --> FIB["Fibers bridge cracks"]
    FIB --> TOUGH["Post crack toughness and ductility"]
```

Remember: each special concrete solves one problem - SCC solves placing in
congested forms, HPC solves strength and durability with a very low w/c and
silica fume, and FRC solves brittleness by bridging cracks with fibers.
