# HV testing techniques & standards

High-voltage testing proves apparatus against its rated stresses using procedures
fixed by **IEC** standards (notably **IEC 60060** for the techniques and **IEC
60071** for insulation coordination), so results are comparable worldwide. The
core test families are:

- **Power-frequency withstand** — apply rated AC for a fixed time (often 1 min);
  the insulation must not flash over.
- **Lightning-impulse (LI)** — apply the standard $1.2/50\,\mu s$ wave at the
  rated BIL, both polarities, counting flashovers against an allowed number.
- **Switching-impulse (SI)** — the slow $250/2500\,\mu s$ wave for EHV apparatus.
- **DC withstand** — for DC apparatus and cables.

Tests are either **type tests** (prove a design), **routine tests** (every unit
on the production line) or **on-site/commissioning tests**. A representative HV
test bay wires a source, a divider for measurement and the test object together:

```mermaid
flowchart LR
  SRC["HV source (AC / impulse / DC)"] --> CR["coupling / control"]
  CR --> DUT["test object (DUT)"]
  DUT --> DIV["measuring divider"]
  DIV --> MEAS["peak / waveshape recorder"]
  DUT --> PD["PD detector"]
```

Crucially, many tests are **non-destructive withstand** checks: the goal is to
confirm the equipment survives the rated stress, not to find its breakdown limit.
The sensitive diagnostic that reveals *hidden* weakness without destroying the
sample is partial discharge — next.

**Next:** measuring the discharges that precede failure.
