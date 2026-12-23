# Closed-loop control of converters

Open-loop $V_{out} = D V_{in}$ assumes a fixed input and load - neither is true.
A real converter **measures** its output and adjusts the duty cycle to hold it
steady against input and load changes. That's a feedback loop, exactly like the
Control Systems track.

```mermaid
flowchart LR
  REF["Vref"] --> SUM(("error"))
  SUM --> COMP["compensator (PID-like)"]
  COMP --> PWM["PWM modulator (sets D)"]
  PWM --> CONV["power stage (buck)"]
  CONV --> VOUT["Vout"]
  VOUT --> SUM
```

## Voltage-mode vs current-mode control

- **Voltage-mode** - the compensator acts on the output-voltage error alone.
  Simple, but the LC filter's resonant double pole makes the loop harder to
  stabilise.
- **Current-mode** - an inner loop also regulates the inductor **current** each
  cycle. This tames the LC pole, gives inherent current limiting, and is the
  industry default; it needs **slope compensation** above 50% duty to avoid
  sub-harmonic oscillation.

## Stability is a Bode problem

The power stage plus its LC filter is a (usually second-order) plant; the
**compensator** shapes the loop gain for adequate **phase margin** and crossover
- the same gain/phase-margin reasoning from the Control track. Get it wrong and
the converter rings or oscillates audibly.

```matlab
% Conceptual: a type-II/III compensator shapes the loop for phase margin.
fc = 50e3;              % target crossover (~ fsw/10)
% design poles/zeros so phase margin ~ 45-60 deg (see Control track).
```

```python
fc = 50e3               # target crossover (~ fsw/10)
# place compensator zeros/poles for ~45-60 deg phase margin
```

> **Practical insight:** target a crossover near $f_{sw}/10$ and keep ~45-60
> degrees of phase margin. Current-mode control is the safe default; reach for a
> type-III compensator when a voltage-mode buck's LC resonance needs taming.

**Next:** simulate a buck converter and see it regulate.
