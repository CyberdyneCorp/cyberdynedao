# Noise in RF: noise figure & Friis

Every component adds noise; in a receiver the *first* blocks set how weak a signal
you can still hear. We measure how much a block degrades the signal-to-noise
ratio with the **noise factor** $F$ (linear) and **noise figure**
$NF = 10\log_{10}F$ (dB):

$$F = \frac{\text{SNR}_{\text{in}}}{\text{SNR}_{\text{out}}} \ge 1.$$

A perfect noiseless block has $F = 1$ ($NF = 0\,\text{dB}$). The thermal floor in a
$1\,\text{Hz}$ bandwidth is $-174\,\text{dBm/Hz}$; sensitivity is that floor plus
bandwidth plus $NF$ plus the required SNR.

For a **cascade**, the famous **Friis formula** combines stages:

$$F_{\text{tot}} = F_1 + \frac{F_2 - 1}{G_1} + \frac{F_3 - 1}{G_1 G_2} + \dots$$

The lesson: later stages' noise is **divided by the gain ahead of them**, so the
**first stage dominates**. That is why a receiver leads with a low-noise,
high-gain LNA.

```mermaid
flowchart LR
  ANT["antenna"] --> LNA["LNA: low F₁, high G₁ (sets the floor)"]
  LNA --> MIX["mixer: higher F₂, but ÷ G₁"]
  MIX --> IFAMP["IF amp: F₃ ÷ G₁G₂ (almost free)"]
```

The plot shows total $F$ as the first-stage gain $G_1$ rises: more front-end gain
suppresses everything behind it, pushing $F_{\text{tot}}$ toward $F_1$.

```plot
{"title": "Friis cascade: high G₁ buries later-stage noise", "xLabel": "first-stage gain G₁ (linear)", "yLabel": "total noise factor F_tot", "xRange": [1, 30], "yRange": [1, 7], "functions": [{"expr": "1.6 + (4-1)/x + (10-1)/(x*8)", "label": "F_tot (F₁=1.6)", "color": "#2563eb"}], "points": [{"x": 1, "y": 1.6, "label": "F₁ floor", "color": "#16a34a", "size": 6}]}
```

**Next:** the other way a chain misbehaves — non-linearity.
