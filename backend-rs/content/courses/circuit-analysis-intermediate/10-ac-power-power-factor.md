\
# AC power & power factor

In AC, the phase between voltage and current splits power into useful work and
sloshing energy. Let $\theta$ be the angle of the load impedance (the angle by
which current lags voltage).

- **Real (average) power** $P = V_\text{rms} I_\text{rms}\cos\theta$ — watts (W).
  The energy actually consumed.
- **Reactive power** $Q = V_\text{rms} I_\text{rms}\sin\theta$ — VAR. Energy that
  flows back and forth into reactances; nets to zero work.
- **Apparent power** $S = V_\text{rms} I_\text{rms}$ — VA. The hypotenuse:
  $S^2 = P^2 + Q^2$.

The **power factor** is

$$\text{pf} = \cos\theta = \frac{P}{S}.$$

The three powers form a right triangle, the **power triangle**:

```mermaid
flowchart LR
  S["Apparent power S (VA) = Vrms·Irms"] --> P["Real power P (W) = S·cos θ"]
  S --> Q["Reactive power Q (VAR) = S·sin θ"]
  P --> REL["S² = P² + Q², pf = cos θ = P/S"]
  Q --> REL
```

A purely resistive load has $\text{pf}=1$ (all power is real). As the load becomes
more reactive, $\theta$ grows, the real power $P=S\cos\theta$ drops, and the
utility carries extra current for no useful work. Sweep $\theta$ — pf is highest
at $\theta = 0$ and collapses toward $90°$:

```plot
{"title": "Power factor cos θ falls as the load gets more reactive", "xLabel": "phase angle θ (rad)", "yLabel": "power factor cos θ", "xRange": [0, 1.57], "yRange": [0, 1.1], "functions": [{"expr": "cos(x)", "label": "pf = cos θ", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "resistive: pf = 1", "color": "#dc2626", "size": 6}]}
```

Because a low power factor means wasted current and bigger conductors, industrial
plants add **power-factor-correction** capacitors to cancel inductive $Q$ and push
pf back toward 1.

**Next:** test what you've learned.
