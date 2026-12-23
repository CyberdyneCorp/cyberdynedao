# Serviceability: cracking and deflection

A member can be perfectly safe against collapse yet unfit for use - if it
sags visibly or cracks badly. **Serviceability limit states** check
behaviour under **service (unfactored) loads**, focusing on **deflection**
and **crack width**.

**Cracking.** Because concrete is weak in tension, reinforced concrete is
**expected to crack** - that is how the steel picks up tension. The goal is
not zero cracks but **controlled** crack width, so cracks stay narrow
enough to protect the steel from corrosion and to look acceptable. Codes
limit crack width (for example around **0.3 mm** for typical interior
exposure in NBR 6118 and EC2, tighter for aggressive environments). Narrow
cracks are achieved by using **more, smaller-diameter bars at closer
spacing** rather than a few large bars, and by limiting steel stress under
service load.

**Deflection.** Excessive deflection cracks partitions, ponds water on
roofs, and alarms occupants. Two effects matter:

- **Immediate deflection** under load, computed with an **effective moment
  of inertia** that accounts for cracking (a cracked section is less stiff
  than the gross section).
- **Long-term deflection** from **creep and shrinkage**, which can multiply
  the immediate value by roughly **2 to 3** over years. Compression steel
  reduces long-term deflection by restraining creep.

The simplest control is the **span-to-depth ratio**: keep it below code
limits and detailed deflection calculation is often unnecessary.

```text
Deflection control - span/depth (L/d) guidance (order of magnitude):
  Simply supported beam   L/d  ~  16 to 20
  Continuous beam         L/d  ~  21 to 26
  Cantilever              L/d  ~  7  to 8

Crack-width intuition:
  Same As, smaller bars closer together  ->  narrower cracks
  Lower service steel stress             ->  narrower cracks

Long-term deflection (simple multiplier form):
  delta_total = delta_immediate * (1 + lambda_creep)
  lambda_creep often 2 to 3  ->  long-term sag is dominated by creep
```

Serviceability is checked at service load, not factored load, because the
question is how the structure behaves in everyday use - not whether it
finally collapses.

```mermaid
graph TD
    SERV["Service load behaviour"] --> CRACK["Crack width control"]
    SERV --> DEFL["Deflection control"]
    CRACK --> BARS["More smaller bars closer spaced"]
    CRACK --> STRESS["Limit service steel stress"]
    DEFL --> IMM["Immediate cracked stiffness"]
    DEFL --> LONG["Long term creep and shrinkage"]
    LONG --> COMP["Compression steel reduces creep sag"]
```

Remember: serviceability is checked under everyday loads - concrete is
meant to crack, so control the crack width, and keep deflection in check
with span-to-depth limits and awareness of long-term creep.
