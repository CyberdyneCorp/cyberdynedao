# Grid connection of renewables: inverters

PV panels and batteries produce **direct current (DC)**; the grid and most loads
run on **alternating current (AC)**. The bridge is the **inverter** — a power-
electronics box that synthesises a clean AC sine wave from DC.

How it works in one line: fast semiconductor switches (**IGBTs** or **MOSFETs**)
chop the DC and a filter smooths the result into a sinusoid at grid frequency
(50/60 Hz), matched in **voltage, frequency and phase** to the grid.

A grid-tied PV system is a short chain:

```mermaid
flowchart LR
    A[PV array<br/>DC] --> B[DC combiner /<br/>MPPT input]
    B --> C[Inverter<br/>DC to AC + MPPT]
    C --> D[AC filter +<br/>protection]
    D --> E[Meter]
    E --> F[Grid / loads]
    B -.optional.-> G[Battery<br/>storage]
    G -.-> C
```

A grid-tied inverter does three jobs at once:
- **MPPT** — continuously hunts the panel's maximum power point (last lesson's
  P-V peak) as sun and temperature change.
- **Synchronisation** — locks its output to the grid's voltage and phase.
- **Protection** — **anti-islanding**: if the grid goes down it must disconnect,
  so it never back-feeds a line a worker thinks is dead.

This is what "inverter-based generation" means — and why grid stability now
depends on software and switches, not just spinning mass. We will revisit that
tension (grid-forming vs grid-following) in the Advanced course.

**Next:** how we measure and price all this energy.
