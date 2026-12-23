# Conducted emissions & filtering

Below ~30 MHz, interference mostly escapes by **conduction** — riding out on the
**power and signal cables**. The cure is **filtering**: insert components that
present a high impedance to noise (or shunt it back to its source) while passing the
wanted signal/power.

**The two noise modes set the filter design** (grounding lesson, applied):

- **Differential-mode (DM)** noise — between line and neutral (the normal current
  loop). Filtered by a **series inductor** and an **X-capacitor** (line-to-line).
- **Common-mode (CM)** noise — line and neutral together, returning via earth.
  Filtered by a **common-mode choke** (both lines wound on one core so DM current's
  fields cancel but CM current sees high impedance) and **Y-capacitors**
  (line-to-earth).

A typical **mains EMI filter** combines these:

```
line  ──[CM choke]──┬──[X-cap]──┬── load
neut  ──[CM choke]──┘   |  |     └──
                    [Y]      [Y]
                     └── earth ──┘
```

**How a filter attenuates** — it's an **impedance mismatch** deliberately placed in
the noise path. A simple **LC low-pass** gives **−40 dB/decade** above its corner
frequency `f_c = 1/(2π√(LC))`: pick f_c **below** the noise band and **above** the
wanted band. More stages → steeper roll-off. The **insertion loss** vs frequency is
the filter's figure of merit.

**Practical filtering realities (where beginners go wrong):**

- **Filter at the boundary.** Place the filter right where the cable **enters/exits
  the enclosure**, bonded to the chassis — otherwise noise couples around it.
- **Components aren't ideal.** A capacitor has series inductance (**ESL**) and a
  **self-resonant frequency** above which it becomes inductive and stops filtering;
  an inductor has parallel capacitance. Real filters are chosen for the **actual
  noise frequency**.
- **Ferrites / ferrite beads** add frequency-dependent **resistance** that
  **dissipates** high-frequency noise as heat — cheap, common, great on cables and
  power lines (a clip-on ferrite is the classic "lump" on a cable).
- **Match the filter to the impedance:** a series element (inductor/ferrite) works
  best facing a low-impedance source; a shunt element (cap) facing a high-impedance
  source.

The takeaway: **conducted EMI is solved by filtering at the port**, with the filter
topology (DM vs CM elements) matched to the dominant noise mode and tuned to the
offending frequency. You'll compute an LC filter's attenuation next.
