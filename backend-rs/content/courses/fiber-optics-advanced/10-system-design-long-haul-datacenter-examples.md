# System design: long-haul & datacenter examples

Designing a link is choosing technologies so that **both** the power budget and
the dispersion/OSNR budget close, at the target BER, with margin. Two very
different regimes show the trade-offs.

## Long-haul DWDM (e.g. 1500 km)

- **Fiber/band:** SMF in the C-band ($1550\,$nm, $\alpha \approx 0.2\,$dB/km).
- **Capacity:** DWDM, ~80 channels on the $50\,$GHz grid.
- **Reach vs loss:** EDFAs every $\sim 80\,$km; the chain is **OSNR-limited**, so
  set launch power to the nonlinear optimum from the previous lesson.
- **Reach vs dispersion:** **coherent + DSP** equalises CD and PMD; QPSK or
  16-QAM per the available OSNR; strong **FEC** buys several dB of margin.

## Datacenter interconnect (e.g. 100 m – 2 km)

- **Fiber/band:** MMF at $850\,$nm (very short) or SMF at $1310\,$nm (zero
  dispersion) for a few km.
- **Scheme:** cheap, low-power **IM-DD** with **PAM4**; no amplifiers, no coherent
  DSP — cost and power per bit dominate, not reach.
- **Budget:** loss-limited and connector-loss-sensitive; dispersion is negligible
  at these lengths.

A first-pass feasibility check is just the loss-limited reach again — received
power must stay above sensitivity over the whole span:

```plot
{"title": "Design check: received power vs span for two regimes", "xLabel": "distance (km)", "yLabel": "received power (dBm)", "xRange": [0, 100], "yRange": [-35, 5], "functions": [{"expr": "0 - 0.22*x", "label": "C-band 1550 nm (0.22 dB/km)", "color": "#2563eb"}, {"expr": "3 - 0.35*x", "label": "1310 nm DC link (0.35 dB/km)", "color": "#f59e0b"}, {"expr": "-28", "label": "receiver sensitivity", "color": "#dc2626"}]}
```

The discipline is always the same: **list every gain and loss, confirm the worst
case still has margin, then pick the cheapest technology that closes both
budgets.** Long-haul spends money on coherent optics and amplifiers; datacenters
spend it on the lowest cost-per-bit.

**Next:** test what you've learned.
