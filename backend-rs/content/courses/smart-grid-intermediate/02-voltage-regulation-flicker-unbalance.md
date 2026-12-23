# Voltage regulation, flicker & unbalance

Beyond fast events, three steady-state voltage problems matter:

- **Regulation** — keeping voltage within a band (e.g. ±5% of nominal) along a
  feeder as load varies. Voltage **drops with distance and load**
  ($\Delta V \approx IR + IX$). Tools: on-load tap-changers, line voltage
  regulators, switched capacitor banks, and increasingly inverter $Q$ support.
- **Flicker** — rapid, repetitive voltage fluctuations (from arc furnaces, wind
  gusts, large cyclic loads) that make lamps visibly shimmer. Quantified by the
  short-term flicker index $P_{st}$; the human eye is most sensitive around
  8.8 Hz.
- **Unbalance** — the three phases carrying unequal voltage/current, usually from
  uneven single-phase loading. The **voltage unbalance factor** is the
  negative-sequence over positive-sequence magnitude; even 2% badly overheats
  three-phase motors.

Voltage falling along a loaded feeder, before and after a mid-feeder regulator
boosts it back up:

```plot
{"title": "Feeder voltage profile: drop with distance, then regulator boost", "xLabel": "distance along feeder (km)", "yLabel": "voltage (pu)", "xRange": [0, 10], "yRange": [0.9, 1.05], "grid": true, "functions": [{"expr": "1 - 0.012*x", "label": "uncorrected", "color": "#dc2626"}, {"expr": "1 - 0.012*x + 0.05*(1/(1+exp(-4*(x-5))))", "label": "with regulator at 5 km", "color": "#2563eb"}]}
```

**Next:** the power-electronic devices that fix these at the speed of light.
