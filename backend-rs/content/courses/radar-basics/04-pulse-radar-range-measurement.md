# Pulse radar & range measurement

A **pulsed radar** transmits a short burst of duration $\tau$, then listens. The
echo's round-trip delay $t$ gives the range directly:

$$R = \frac{c\,t}{2}.$$

Pulses repeat at the **pulse repetition frequency** (PRF), so the interval
between pulses is the **PRI** $T = 1/\text{PRF}$. That interval sets two limits:

- **Maximum unambiguous range.** A radar can't tell whether an echo belongs to
  the pulse just sent or a previous one. If a target is farther than light can
  travel out-and-back within one PRI, its echo arrives *after* the next pulse and
  appears at a false short range — a **range ambiguity**. The unambiguous range is
  $$R_{\text{ua}} = \frac{c\,T}{2} = \frac{c}{2\,\text{PRF}}.$$
- **Range resolution.** Two targets are separable only if their echoes don't
  overlap, which needs them $\Delta R = c\tau/2$ apart. Shorter pulses → finer
  resolution (but less energy — the tension pulse compression later resolves).

There's a direct trade: a **low PRF** gives long unambiguous range but coarse
velocity measurement; a **high PRF** gives clean velocity but short unambiguous
range. Watch unambiguous range shrink as PRF rises:

```plot
{"title": "Unambiguous range vs PRF (Rua = c / 2·PRF)", "xLabel": "PRF (kHz)", "yLabel": "unambiguous range (km)", "xRange": [0.5, 10], "yRange": [0, 320], "functions": [{"expr": "150/x", "label": "Rua = 150 / PRF[kHz]", "color": "#2563eb"}], "points": [{"x": 1, "y": 150, "label": "1 kHz → 150 km", "color": "#16a34a", "size": 7}, {"x": 5, "y": 30, "label": "5 kHz → 30 km", "color": "#dc2626", "size": 7}]}
```

**Next:** what makes a target a strong or weak echo — its cross-section.
