
# Scaling laws and allometry

Organisms and structures cannot simply be scaled up: as a shape grows by a linear
factor $L$, **area** grows as $L^2$ and **volume (mass)** as $L^3$. Strength
follows cross-sectional area, but weight follows volume — so big things are
**relatively weaker**. This square-cube law explains why an ant lifts many times
its weight while an elephant has thick, pillar-like legs.

Biologists capture such relations with **allometry**, $Y = a\,M^{b}$, a power law
between a trait $Y$ and body mass $M$. Plotted on log axes it is a straight line
of slope $b$. Bone cross-section, metabolic rate ($b\approx 3/4$, Kleiber's law)
and limb thickness all follow allometric scaling.

```mermaid
flowchart LR
  L["Linear size L"] --> A["Area ~ L^2 (strength)"]
  L --> V["Volume ~ L^3 (weight)"]
  A --> R["Stress ~ weight/area ~ L"]
  V --> R
  R --> NEED["Bigger -> stockier to keep stress bounded"]
```

The consequence for design: a part that works at one scale may fail when enlarged,
because self-weight stress rises **linearly with size**:

```plot
{"title": "Self-weight stress vs linear scale (square-cube law)", "xLabel": "scale factor L", "yLabel": "relative self-weight stress", "xRange": [1, 10], "yRange": [0, 11], "grid": true, "functions": [{"expr": "x", "label": "stress ~ weight/area ~ L", "color": "#dc2626"}]}
```

So biomimetic shapes are **size-specific**: copy the principle, then re-tune
proportions for your actual scale and material.

**Next:** cellular materials, lattices and foams.
