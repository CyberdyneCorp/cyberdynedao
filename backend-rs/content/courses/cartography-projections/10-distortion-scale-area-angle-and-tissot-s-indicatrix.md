# Distortion: scale, area, angle and Tissot's indicatrix

Since every projection distorts, we need a way to **see and measure** the
distortion. Four things vary across a projected map:

- **Scale distortion** - the ratio of distance on the map to true distance
  changes from place to place. The **scale factor** is 1.0 only along the
  standard line(s); elsewhere it is greater or less than 1.
- **Area distortion** - regions grow or shrink. Zero in equal-area
  projections, large near the poles in Mercator.
- **Angular (shape) distortion** - the shape of small features is skewed.
  Zero in conformal projections.
- **Direction distortion** - bearings are wrong except from special points.

The classic tool for visualising all of this at once is **Tissot's
indicatrix**: draw a tiny circle at points across the globe and see what
the projection does to it.

- On a **conformal** map the indicatrix stays a **circle** (shape kept)
  but changes **size** (scale/area vary).
- On an **equal-area** map the indicatrix becomes an **ellipse** of the
  **same area** everywhere (area kept) but changing **shape**.
- A circle that stays a circle of constant size would mean no distortion -
  impossible except along the standard line.

```text
Tissot at a point gives two principal scale factors, h and k:
    conformal   ->  h == k        (circle, varying size)
    equal area  ->  h * k == 1    (ellipse, constant area)

Mercator scale factor grows with latitude:
    k = 1 / cos(phi)
    phi = 60 deg  ->  k = 1 / cos(60) = 2.0   (twice too long)
```

```mermaid
graph TD
    PROJ["Any projection"] --> TIS["Tissot indicatrix tiny circle"]
    TIS --> CONF["Conformal keeps circle shape"]
    TIS --> EQA["Equal area keeps ellipse area"]
    CONF --> SCALE["Scale and area distortion remain"]
    EQA --> SHAPE["Shape distortion remains"]
```

Remember: Tissot's indicatrix makes distortion visible - circles that keep
their shape mean conformal, ellipses that keep their area mean equal-area,
and the scale factor tells you exactly how stretched each spot is.
