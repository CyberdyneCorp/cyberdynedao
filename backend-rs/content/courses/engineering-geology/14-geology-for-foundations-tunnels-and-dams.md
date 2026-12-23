# Geology for foundations, tunnels and dams

Everything so far - rock type, weathering, structures, groundwater,
hazards, investigation - feeds one purpose: designing structures that
work with the ground. Three classic problems show how.

**Foundations** transfer a structure's load into the ground. If competent
ground is shallow, a **shallow foundation** (a footing or raft) spreads
the load near the surface. If good ground is deep - beneath soft or
weathered material - **deep foundations** (piles) carry the load down to
it. The ground must resist without failing (**bearing capacity**) and
without settling too much (**settlement**).

```text
Shallow footing check (simplified):
  bearing pressure  q = P / A     (load / footing area)
  require:  q <= q_allow = q_ult / FoS   (FoS often 3 for bearing)

Example: column load P = 900 kN, allowable q_allow = 200 kPa
  required area A >= P / q_allow = 900 / 200 = 4.5 m2
  -> a footing about 2.2 m x 2.2 m
```

**Tunnels** are built entirely within the ground, so geology is
everything. The **rock mass quality** decides how it behaves and what
support it needs. Weak, blocky or squeezing ground needs heavy support; a
**fault or water-bearing zone** intersected underground can flood or
collapse the heading. Classification systems (**RMR**, the **Q-system**,
both fed by RQD, joint condition and groundwater) turn the ground model
into support recommendations.

**Dams** impound water, so two geological questions dominate: can the
foundation carry the load without failing, and will water **leak**
through or under it? A permeable or faulted foundation can lose the
reservoir or, worse, suffer **internal erosion (piping)** where seeping
water carries soil particles away - a leading cause of embankment dam
failure. The classic treatment is a **grout curtain** to cut off seepage
under the dam.

```mermaid
graph TD
    GM["Ground model"] --> FND["Foundations bearing and settlement"]
    GM --> TUN["Tunnels rock mass and support"]
    GM --> DAM["Dams stability and seepage"]
    FND --> SAFE["Safe structure"]
    TUN --> SAFE
    DAM --> SEEP["Control seepage with grout curtain"]
    SEEP --> SAFE
```

Remember: the same ground model answers different questions for each
structure - bearing and settlement for foundations, rock-mass support for
tunnels, stability and seepage control for dams.
