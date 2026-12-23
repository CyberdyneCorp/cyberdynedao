# EMC by design: layout & stackup

The cheapest EMC fix costs nothing because it's **designed in** before the first
prototype. By the time you're in the chamber, options are limited to shields,
ferrites, and gaskets bolted on; the real wins are in **PCB layout and stackup** —
where EMC, signal integrity, and power integrity are the **same problem** (control
the return current and the loops).

**The stackup is the foundation.** A good multilayer stackup puts **signal layers
adjacent to solid reference planes**, giving every signal a tight, continuous return
path directly beneath it. A bad stackup (signals with no nearby plane, or planes
split under signals) guarantees large loops → emissions and susceptibility.
Power-ground plane pairs close together also add high-frequency decoupling
capacitance.

**The highest-impact layout rules (roughly in order):**

- **Continuous reference planes / control return paths.** Never route a high-speed
  signal across a **plane split** or gap — its return current detours into a large
  radiating loop. This single rule prevents most failures.
- **Minimise loop areas.** Keep signal and its return adjacent; keep decoupling caps
  tight to power pins so transient current loops stay small and local.
- **Partition the board.** Group by function/noise — keep **noisy** sections
  (SMPS, clocks, motor drivers, digital) **away from quiet** ones (analog, RF,
  sensors); control where currents cross between regions.
- **Control clock/edge routing.** Route clocks and fast signals over solid planes,
  away from board edges and connectors; **slow edges** that don't need to be fast.
- **Treat the board edge & connectors.** Keep high-speed signals and noisy planes
  **away from the edge** (edges radiate); filter/ground at connectors where cables
  attach (the dominant radiators).
- **Stitch grounds.** Sew ground planes together with **vias** (especially near
  layer transitions and the board perimeter — "via fencing") so return current has a
  low-inductance path and planes don't resonate.

**Component & power choices** matter too: low-EMI SMPS (or spread spectrum, next
lesson), edge-rate-controlled drivers, on-board filtering at I/O.

The professional mindset: **EMC is a layout discipline first**, a shielding/filtering
discipline second. A board designed with continuous return paths, small loops,
sensible partitioning, and treated connectors often passes with margin and **no**
shield — while a poorly-laid-out board can't be rescued by any amount of bolted-on
metal. Design it in; don't bolt it on.
