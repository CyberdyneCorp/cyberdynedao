# Transmission lines & characteristic impedance

A **transmission line** is any interconnect long enough to show distributed
behaviour: a PCB trace over a ground plane, a cable, a connector. Its defining
property is **characteristic impedance, Z₀** — the ratio of voltage to current of
a wave travelling down the line, set purely by the line's **geometry and
materials** (not its length):

$$ Z_0 = \sqrt{\frac{L}{C}} $$

where L and C are the inductance and capacitance **per unit length**. For PCB
traces, Z₀ depends on trace width, dielectric height, and the dielectric constant
(εr). Common controlled impedances: **50 Ω** (single-ended RF/digital), **100 Ω**
(differential pairs like USB/Ethernet).

A signal launched onto the line travels at the **propagation velocity**:

$$ v = \frac{c}{\sqrt{\varepsilon_r}} $$

In typical PCB dielectric (εr ≈ 4), that's roughly **half the speed of light** —
about **6 inches/ns** (15 cm/ns), or a delay of ~**170 ps/inch**. This finite
delay is the whole reason distributed effects exist.

Two common PCB geometries:

- **Microstrip** — a trace on an outer layer over one reference plane (faster, but
  fields are partly in air).
- **Stripline** — a trace buried between two planes (slower, but better shielded
  and lower emissions).

The crucial mental shift: **Z₀ is not a resistance you can measure with an
ohmmeter** — a lossless line draws no DC current. It's the **dynamic** impedance a
fast edge "sees" as it propagates, before any reflection returns. As long as the
source impedance, the line Z₀, and the load impedance all **match**, the edge
travels down and is absorbed cleanly. The instant they **don't** match, you get
reflections — the subject of the next lesson, and the central SI problem.

Controlling Z₀ — "**impedance-controlled routing**" — is therefore the foundation
of high-speed PCB design: the board house manufactures traces to a specified Z₀
(±10%), and your job is to keep the signal's environment uniform so that
impedance stays constant end to end.
