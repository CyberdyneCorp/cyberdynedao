# Phase-locked loops: the building blocks

A **phase-locked loop (PLL)** is a feedback system that forces an oscillator's
phase to track a reference. In lock, the output frequency is an exact (and
optionally multiplied) copy of the input. Four blocks:

```mermaid
flowchart LR
  REF["reference clock"] --> PFD["phase/frequency detector"]
  PFD --> CP["charge pump"]
  CP --> LF["loop filter (low-pass)"]
  LF --> VCO["voltage-controlled oscillator"]
  VCO --> OUT["output clock"]
  OUT --> DIV["divide by N"]
  DIV --> PFD
```

- **Phase/frequency detector (PFD)** — outputs UP/DOWN pulses proportional to the
  phase error between the reference and the divided feedback.
- **Charge pump (CP)** — converts those pulses into a current that dumps charge
  onto the loop filter, nudging the control voltage.
- **Loop filter** — a low-pass that turns the charge into a smooth control voltage
  and sets the loop's dynamics (it is the compensator).
- **VCO** — its frequency $f_{out} = f_0 + K_{VCO}\,V_{ctrl}$ follows the control
  voltage; gain $K_{VCO}$ in Hz/V.

With a **÷N** in the feedback, the loop drives the *divided* output to match the
reference, so $f_{out} = N f_{ref}$ — a frequency multiplier. That single idea is
the basis of frequency synthesis, covered later.

**Next:** how fast and how stably the loop locks — PLL dynamics.
