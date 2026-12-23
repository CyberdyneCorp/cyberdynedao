# The multimeter

The **digital multimeter (DMM)** is the most-used instrument in electronics —
voltage, current, resistance, and more. Using one *correctly* (vs just reading the
display) is a real skill, full of subtle traps.

**What it measures and how you connect it:**

- **Voltage (in parallel)** — across the two points. A good voltmeter has **very
  high input impedance** (≥ 10 MΩ) so it draws almost no current.
- **Current (in series)** — you **break the circuit** and route current through the
  meter. A good ammeter has **very low impedance** (a shunt). *Never* put it across
  a voltage — a low-impedance ammeter across a supply is a short (blown fuse).
- **Resistance** — the meter sources a known current and measures voltage; only on a
  **powered-off, isolated** component.

**The loading effect — the classic measurement error.** Connecting the meter
**changes the circuit you're trying to measure**:

- A voltmeter's finite input impedance forms a divider with high source impedances,
  reading **low**. Measuring a 1 MΩ node with a 10 MΩ meter reads ~9% low. Rule:
  the meter impedance must be **≫** the circuit impedance at that node.
- An ammeter's **burden voltage** (its small series resistance × current) drops
  voltage and disturbs the circuit.

Loading is **systematic** — predictable and correctable if you know the impedances.

**True-RMS vs averaging.** AC measurement matters here: a cheap "average-responding"
meter is only accurate for **pure sine waves**; a **true-RMS** meter correctly
measures the **heating value** of *any* waveform (PWM, distorted, spiky) — essential
for modern electronics with non-sinusoidal signals.

**Specs to read:** accuracy is quoted as **±(% of reading + number of counts/
digits)** — e.g. ±(0.5% + 2 digits). The "+digits" term dominates at low readings.
A "**6½-digit**" bench DMM resolves far finer (and is more accurate) than a 3½-digit
handheld — but remember **resolution ≠ accuracy**.

The discipline: pick the right **mode and connection**, respect **input impedance/
burden** so you don't load the circuit, use **true-RMS** for non-sine AC, and
interpret the **accuracy spec** — so the number on the display actually means what
you think it means.
