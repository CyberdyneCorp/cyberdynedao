# ESD: electrostatic discharge

**Electrostatic discharge** is a sudden transfer of charge — the spark when you
touch a doorknob — and it's both a **reliability killer** (it destroys components)
and a mandatory **immunity test** (IEC 61000-4-2). An ESD event is brutally fast and
high-voltage: **kilovolts**, rising in **under a nanosecond**, with peak currents of
**amperes**. That sub-nanosecond edge is enormously broadband (rise-time/bandwidth
again), so ESD couples everywhere.

**Two faces of ESD:**

- **Component damage (manufacturing/handling)** — a human or machine discharges into
  a sensitive part, punching through thin gate oxides or fusing tiny traces. Modeled
  by the **Human Body Model (HBM)**, **Charged Device Model (CDM)**, and Machine
  Model — chips are rated to withstand a certain HBM/CDM voltage. Controlled with
  **ESD-safe handling**: wrist straps, mats, ionizers, grounded workstations.
- **System immunity (in the field)** — a user zaps the product (a connector, a
  button, a seam). The product must **survive and keep working** to pass. Tested by
  zapping with an **ESD gun** at specified kV via **contact** and **air** discharge.

**Designing for ESD immunity** — give the energy a **safe path** to chassis/ground
that **bypasses** sensitive circuitry:

- **TVS diodes / ESD-protection devices** at every exposed port (USB, buttons,
  connectors) — they clamp the voltage and **shunt the surge** to ground in
  picoseconds, before it reaches the chip. Place them **right at the connector**,
  with a **short, low-inductance** path to a solid ground.
- **Spark gaps / creepage & clearance** — physical layout so the discharge arcs to
  a safe point (e.g. a guard ring near a connector) rather than into the circuit.
- **Ground/chassis strategy** — a low-impedance chassis path to carry the surge
  away; keep sensitive traces away from exposed metal.
- **Series resistance/ferrites** on exposed lines to limit the surge current that
  reaches the IC.

The key insight echoes the whole track: ESD is a **fast transient seeking a return
path** — if you don't *provide* a safe, low-inductance path to ground at the entry
point, it will find its own destructive path **through your circuit**. Robust
products **route the discharge** to chassis at the boundary (TVS + grounding) and
keep its broadband energy out of the sensitive electronics. ESD design is immunity
design at its most demanding — and a frequent cause of field failures when
neglected.
