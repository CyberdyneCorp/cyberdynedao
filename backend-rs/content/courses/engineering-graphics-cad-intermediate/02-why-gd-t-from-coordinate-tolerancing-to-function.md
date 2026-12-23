
# Why GD&T: from coordinate tolerancing to function

Plus/minus coordinate tolerancing on a hole's $x$ and $y$ position produces a
**square** tolerance zone. But function — will the bolt pass? — depends on radial
distance from true position, which is circular. The corners of the square allow
positions farther than the sides, so a square zone *rejects good parts at the
sides and accepts marginal ones at the corners*. The diagonal is $\sqrt 2 \approx
1.41\times$ the side, so GD&T's round zone legitimately gains ~57% more usable
area:

$$A_{\square} = (2t)^2, \qquad A_{\bigcirc} = \pi\left(t\sqrt2\right)^2 = 2\pi t^2,
\qquad \frac{A_{\bigcirc}}{A_{\square}} = \frac{\pi}{2} \approx 1.57.$$

```plot
{"title": "Position error allowed vs direction: square (+/-) vs round (true position) zone", "xLabel": "angle (rad)", "yLabel": "max radial error (relative)", "xRange": [0, 1.57], "yRange": [0, 1.6], "grid": true, "functions": [{"expr": "1/cos(x)", "label": "square zone boundary", "color": "#dc2626"}, {"expr": "1.41", "label": "round zone (uniform)", "color": "#16a34a"}]}
```

**GD&T** (Geometric Dimensioning & Tolerancing, ASME Y14.5 / ISO 1101) controls
*geometry* — form, orientation, location, runout — relative to functional
**datums**, not just point-to-point distances. It captures design intent, enables
functional gaging, and unlocks **bonus tolerance**.

```mermaid
flowchart LR
  CT["Coordinate +/- tolerancing"] --> P1["Square zone - rejects good parts"]
  CT --> P2["No datum reference - ambiguous setup"]
  GDT["GD&T per ASME Y14.5"] --> B1["Round/functional zones"]
  GDT --> B2["Datum reference frame"]
  GDT --> B3["Bonus tolerance at MMC"]
```

**Next:** the fourteen geometric characteristic symbols and how to read a feature control frame.
