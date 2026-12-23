# Practical design, SPICE & measurement

The gap between a circuit that works on paper and one that works on a bench is
where engineering lives.

## Simulate before you solder: SPICE

**SPICE** (Simulation Program with Integrated Circuit Emphasis) does exactly
what the Basics lab did - nodal analysis - but with nonlinear device models and
across DC, AC, and transient analyses. Modern tools (LTspice, ngspice, KiCad's
simulator) let you sweep components and find problems before building anything.
Python's own ecosystem (`PySpice`, `lcapy`, `scikit-rf`) scripts and analyses
circuits programmatically.

## The non-idealities that bite

- **Noise** - thermal (Johnson) noise sets a noise floor; keep sensitive nodes
  high-impedance-aware and bandwidth-limited.
- **Parasitics** - every wire has inductance, every pair of traces a
  capacitance; at high frequency these dominate.
- **Decoupling** - put capacitors next to every chip's power pins so it can draw
  fast current locally instead of through inductive traces.
- **Grounding & layout** - a shared ground trace turns into a shared error; star
  grounds and ground planes matter as much as the schematic.
- **Thermal** - power devices need the heat to go somewhere (ratings, heatsinks).

## Measure it: the bench

An engineer's senses are the **multimeter** (DC volts/ohms/continuity), the
**oscilloscope** (voltage vs. time - your window into transients and ripple),
the **function generator** (stimulus), and the **power supply**. Probe, compare
to your model, and reconcile the difference - that loop is how real skill is
built.

## The throughline

Charge moving under voltage, shaped by R, L, and C, switched and amplified by
diodes and transistors, organised by op-amps and feedback, and powered by
converters - that's all of electronics, from a sensor front-end to a CPU's power
rail. Model it (MATLAB/Python/SPICE), respect the non-idealities, measure it, and
iterate. The components change; the laws - Ohm and Kirchhoff - never do.

**Next:** the final check.
