# Reflections & the reflection coefficient

When a travelling wave reaches a point where the impedance **changes** — the end
of the line, a connector, a via, a stub — part of its energy **reflects back**
toward the source, like an echo. Reflections are *the* classic SI problem: they
cause **ringing**, overshoot/undershoot, and false logic transitions.

The fraction reflected at a boundary between impedance Z₀ and a load Z_L is the
**reflection coefficient Γ** (gamma):

$$ \Gamma = \frac{Z_L - Z_0}{Z_L + Z_0} $$

Read off the three cases that tell you everything:

- **Matched (Z_L = Z₀):** Γ = 0 → **no reflection**. All energy absorbed. The goal.
- **Open circuit (Z_L = ∞):** Γ = +1 → **full reflection, same polarity** (voltage
  doubles at the open end).
- **Short circuit (Z_L = 0):** Γ = −1 → **full reflection, inverted**.

Anything between gives a partial reflection; the **sign** tells you whether the
reflected wave adds to (overshoot) or subtracts from (undershoot) the signal.

Reflections happen at **both ends**: the load reflects a wave back, the source
(if mismatched) re-reflects it forward, and so on — the wave **bounces** until it
decays, producing the **ringing** you see on a scope. The settling pattern depends
on both the load and source reflection coefficients.

A related figure of merit, especially in RF, is **VSWR** (Voltage Standing Wave
Ratio):

$$ \text{VSWR} = \frac{1 + |\Gamma|}{1 - |\Gamma|} $$

VSWR = 1 is a perfect match; larger means worse. (VSWR 2:1 ≈ 11% reflected
voltage.)

```plot
{"title": "Reflection magnitude vs load (normalised to Z₀)", "xLabel": "Z_L / Z₀", "yLabel": "|Γ|", "xRange": [0, 5], "yRange": [0, 1], "functions": [{"expr": "abs((x - 1) / (x + 1))", "label": "|Γ| = |(Z_L−Z₀)/(Z_L+Z₀)|", "color": "#dc2626"}]}
```

The cure is **impedance matching** — make Z_L (and/or the source) equal Z₀ so Γ →
0 — which is exactly what **termination** does (next lesson). The takeaway: every
**impedance discontinuity** along a high-speed path is a reflection source, so SI
design is largely about keeping impedance **continuous** and **terminating**
properly. You'll compute Γ and VSWR for real loads next.
