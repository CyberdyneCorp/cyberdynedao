# Grid-forming vs grid-following inverters

As inverter-based generation displaces spinning generators, *who sets the grid's
voltage and frequency?* This is the defining question of a high-renewable grid.

**Grid-following (GFL).** The classic PV/wind inverter. It uses a **phase-locked
loop (PLL)** to *measure* the grid's voltage and frequency, then injects current
in sync. It is a good **citizen** but a **follower** — it needs an existing,
stable grid to lock onto. Fill a grid with only GFL inverters and there is
nothing left to define the reference: the grid cannot start or stand on its own.

**Grid-forming (GFM).** A GFM inverter behaves like a **voltage source**: it sets
its own voltage magnitude and frequency and *holds* them, letting other devices
follow it. It can **black-start** a dead grid and provide **synthetic inertia** —
mimicking the stabilising mass of a spinning generator in software.

| | Grid-following | Grid-forming |
|---|---|---|
| Role | current source, follows | voltage source, leads |
| Needs a live grid? | yes (PLL lock) | no (can black-start) |
| Provides inertia? | no | yes (synthetic) |
| Typical use today | most PV/wind | batteries, microgrids, islands |

**Why it matters now.** Less spinning mass means **lower inertia** — frequency
swings faster after a disturbance. GFM inverters (usually on batteries) backfill
that inertia, which is why grid codes increasingly *require* grid-forming
capability. A microgrid that must run islanded needs at least one GFM source.

**Next:** building those islanded systems — microgrids.
