# Probing & loading effects

A recurring, humbling truth of measurement: **the probe is part of the circuit.**
Connecting any instrument perturbs what you're measuring, and at high frequency the
probe's own characteristics can dominate — you end up measuring the **probe**, not
the signal. Mastering probing is what separates trustworthy measurements from
artifacts.

**The loading a probe adds** (an impedance in parallel with your node):

- **Input resistance** — a **1× passive probe** loads with ~1 MΩ; a **10× probe**
  raises it to ~10 MΩ (and divides the signal by 10). Higher R = less DC/low-freq
  loading.
- **Input capacitance** — the killer at high frequency. Even ~10 pF of probe
  capacitance is a **low impedance** at high frequency (Z_C = 1/(2πfC)), shunting
  the signal and **rounding fast edges**. A 10× probe's lower capacitance is why
  it's preferred for fast signals; **active/FET probes** push capacitance to ~1 pF
  for the fastest work.

**The ground lead is a hidden inductor.** A long ground clip forms a loop with the
probe tip; that **inductance** resonates with the probe capacitance and makes edges
**ring** — an artifact entirely created by the measurement setup. Rule: **keep the
ground connection as short as possible** (use a ground spring/tip, not the long
clip) for high-speed work.

**Probe compensation.** A 10× passive probe has a trimmer that must be adjusted
against the scope's **calibration square wave** so the probe's RC matches the scope
input: over/under-compensated probes distort amplitude and edges. **Always check
compensation** — a 5-second habit that prevents wrong readings.

**Specialised probes:**

- **Current probes** (clamp around a wire; Hall-effect or transformer) measure
  current **without breaking the circuit** — essential for power and EMC
  (common-mode current).
- **Differential probes** measure across two points neither of which is ground
  (floating measurements) — vital for power electronics (you can't just clip ground
  to a high-side node).
- **High-voltage probes** scale dangerous voltages safely.

The discipline: **choose the probe for the measurement** (bandwidth, loading,
floating vs grounded, voltage/current), **minimise loading** (10×/active for fast
signals), **keep ground leads short**, and **compensate** passive probes. The probe
is the first link in the measurement chain — get it wrong and everything downstream,
no matter how good the instrument, is suspect.
