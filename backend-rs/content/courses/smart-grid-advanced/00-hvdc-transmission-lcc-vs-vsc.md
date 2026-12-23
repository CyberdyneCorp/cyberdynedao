# HVDC transmission: LCC vs VSC

For very long distances, submarine cables, or linking two **asynchronous** grids,
**HVDC** beats AC: no reactive charging current on cables, no synchronism
requirement, lower loss, and full control of power flow. The chain is **rectifier
→ DC line → inverter**.

```mermaid
flowchart LR
  ACA["AC grid A"] --> RECT["rectifier (AC->DC)"]
  RECT --> DCL["DC line / cable"]
  DCL --> INV["inverter (DC->AC)"]
  INV --> ACB["AC grid B"]
```

Two converter technologies:

- **LCC** (Line-Commutated Converter) — thyristor valves, commutated by the AC
  grid voltage. Highest power and voltage (multi-GW, ±800 kV "UHVDC"), very
  efficient, but it **consumes reactive power** (~50–60% of rating, needing big
  filter/cap banks), **cannot start into a dead grid**, and reverses power only by
  reversing voltage polarity.
- **VSC** (Voltage-Source Converter, e.g. **MMC**) — IGBT valves switching
  independently of the grid. It **independently controls real and reactive power**,
  can **black-start** and feed passive/weak grids, reverses power by reversing
  current (so it suits **multi-terminal** DC grids), and has a smaller footprint —
  at slightly higher loss and (historically) lower max rating.

Rule of thumb: **LCC for bulk point-to-point**, **VSC for offshore wind,
city-infeed, and DC grids**.

**Next:** how an HVDC link is actually controlled.
