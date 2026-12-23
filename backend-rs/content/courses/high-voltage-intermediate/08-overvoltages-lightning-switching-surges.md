# Overvoltages: lightning & switching surges

Insulation is sized for the **transient overvoltages** that briefly dwarf the
normal operating voltage. They fall into families by origin and speed:

- **Lightning (atmospheric) overvoltages** — a direct strike or an induced surge
  injects a huge, very fast transient (microsecond front, the $1.2/50$ shape).
  Magnitude is largely independent of system voltage, so they dominate the
  insulation design of **lower-voltage** systems.
- **Switching overvoltages** — opening or closing breakers, energising long
  lines, or clearing faults excites the network's inductance and capacitance into
  oscillation. These scale **with** the system voltage (expressed in per-unit of
  peak), so they **dominate EHV/UHV** design where lightning is comparatively
  modest.
- **Temporary overvoltages** — slower, sustained rises (load rejection, earth
  faults, ferranti rise on long lines) lasting cycles to seconds; they set the
  **continuous** duty of arresters.

A useful mental model is per-unit: switching surges typically peak at a few
**per-unit** of normal voltage, and the whole job of protection is to clip the
fast, tall transients before they reach the slow withstand limit of the
apparatus. Which device does the clipping is next.

**Next:** the arrester that clips the surge.
