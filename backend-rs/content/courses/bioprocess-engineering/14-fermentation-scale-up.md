# Fermentation scale-up

A process that works in a 1 L bench reactor must eventually run in a
10,000 L (or larger) production tank. **Scale-up** is hard because you
**cannot keep every variable constant at once** - the geometry and physics
change with size. As a tank gets bigger, its volume grows with the cube of
diameter but its surface area only with the square, so heat removal,
mixing time and oxygen transfer all get relatively harder.

The core problem: you have several candidate **scale-up criteria** and
they conflict.

- **Constant power per unit volume (P/V)** - the most common criterion for
  aerobic cultures, because it roughly preserves **kLa** and oxygen
  transfer.
- **Constant impeller tip speed** - preserves the maximum **shear**;
  chosen for fragile mammalian or mycelial cells.
- **Constant mixing time** - keeps the broth homogeneous, but is usually
  impossible to hold at large scale (mixing time grows with size).
- **Constant Reynolds number** - rarely practical.

You pick the criterion that matters most for your organism and accept that
the others drift. Keeping **geometric similarity** (same shape ratios)
makes the translation more predictable.

```text
Impeller power and tip speed:

  Ungassed power:   P = Np * rho * N^3 * D^5
      Np = power number, rho = density,
      N  = impeller speed (rev/s), D = impeller diameter

  Tip speed:        v_tip = pi * N * D

Constant P/V scale-up (geometrically similar, subscript 1 = small,
2 = large):

  N2 = N1 * (D1 / D2)^(2/3)

Example: N1 = 400 rpm, D1 = 0.1 m, scaling to D2 = 1.0 m
  N2 = 400 * (0.1/1.0)^(2/3) = 400 * 0.215 = 86 rpm
  The big tank turns much slower, yet keeps similar P/V.
```

```mermaid
graph LR
    LAB["Bench 1 L"] --> PILOT["Pilot 100 L"]
    PILOT --> PROD["Production 10000 L"]
    CRIT["Pick scale-up criterion"] --> PV["Constant P per V"]
    CRIT --> TIP["Constant tip speed"]
    PV --> PROD
    TIP --> PROD
```

Remember: you cannot hold everything constant when you scale up - choose
the criterion that governs your process (usually constant P/V to preserve
oxygen transfer) and keep geometric similarity so the translation is
predictable.
