# FACTS devices: SVC, STATCOM & UPFC

**FACTS** (Flexible AC Transmission Systems) are power-electronic controllers that
regulate voltage, reactive power and power flow far faster than mechanical
switches. The main shunt and series families:

- **SVC** (Static Var Compensator) — thyristor-switched capacitors and
  thyristor-controlled reactors that vary $Q$ in steps/ramps. The first
  generation; output sags as voltage sags.
- **STATCOM** (Static Synchronous Compensator) — a voltage-source converter (VSC)
  that *synthesises* a controllable AC voltage behind a reactor. It sources or
  sinks reactive current almost instantly and, crucially, **maintains current
  even at low voltage** (better than SVC during faults).
- **UPFC** (Unified Power Flow Controller) — a shunt + series converter pair that
  controls voltage, *and* the real and reactive power flow on a line
  simultaneously. The most capable (and complex) FACTS device.

A STATCOM exchanges only reactive power by setting its converter voltage relative
to the grid:

```mermaid
flowchart LR
  GRID["AC grid bus"] --- RX["coupling reactor X"]
  RX --- VSC["voltage-source converter (STATCOM)"]
  VSC --- DC["DC capacitor"]
  VSC -. "Vconv > Vgrid -> supply Q" .-> GRID
  VSC -. "Vconv < Vgrid -> absorb Q" .-> GRID
```

If the converter voltage exceeds the bus voltage it **supplies** vars (raising
voltage); if lower, it **absorbs** them. STATCOMs are the workhorse for fast
voltage support at wind farms and weak grid points.

**Next:** generation moving to the edge — distributed generation and microgrids.
