# Fuses & circuit breakers

A relay only *decides*; the **interrupting device** actually breaks the current.

## Fuses

A **fuse** is the simplest protection: a metal element that melts and opens when
too much current flows for too long. It is **self-sensing and self-interrupting**
— no relay, no CT — and it follows an inverse **time-current characteristic**:
the larger the current, the faster it melts.

```plot
{"title": "Fuse melting time vs current (inverse characteristic)", "xLabel": "current (multiples of rating)", "yLabel": "melting time (s)", "xRange": [1.1, 10], "yRange": [0, 8], "functions": [{"expr": "6/(x^2 - 1)", "label": "melt time ~ 1/I^2", "color": "#2563eb"}]}
```

Fuses are cheap and fast but **single-use** (one blows and must be replaced) and
they protect **one phase** only — a blown fuse on one phase leaves a motor
single-phasing.

## Circuit breakers

A **circuit breaker (CB)** is a mechanical switch that can interrupt fault
current on command from a relay, and **re-close** afterwards. The arc that forms
when contacts part is quenched by a medium:

- **Vacuum** (medium voltage, most common today),
- **SF₆ gas** (high voltage, excellent insulation),
- older **oil** and **air-blast** designs.

Key ratings are the **interrupting capacity** (the maximum fault current it can
break, e.g. 40 kA) and the **operating time** (e.g. 2–3 cycles). The breaker
clears when the AC current passes through a natural **zero crossing** — the
medium must de-ionise fast enough to withstand the recovering voltage.

Fuse + relay-and-breaker schemes are combined across the grid: fuses on small
laterals, breakers with relays everywhere current and selectivity matter.

**Next:** test what you've learned.
