# Relay-coordination case study

Let's coordinate a small radial feeder, source → **R3** → **R2** → **R1** → load,
with a fault possible just past R1. All three are inverse-time overcurrent relays;
**R1** is the primary, **R2** backs up R1, **R3** backs up R2.

## Step 1 — fault levels (per-unit)

On a 100 MVA base, the Thévenin impedance to each bus gives the fault current
(from the Intermediate course, $I \approx 1/Z_\text{th}$). Suppose:

| Fault at | $Z_\text{th}$ (pu) | $I_\text{fault}$ (pu) |
|----------|--------------------|------------------------|
| past R1  | 0.20               | 5.0                    |
| past R2  | 0.13               | 7.7                    |
| past R3  | 0.10               | 10.0                   |

## Step 2 — pickups

Set each pickup above its **maximum load** but below the **minimum fault** it must
see. R1 lowest, R3 highest (nearer the stiff source).

## Step 3 — grade from the far end inward

Start at **R1** with the fastest acceptable TMS, then lift **R2** so it trips one
**CTI ≈ 0.3 s** *slower* than R1 at the R1-fault current, and **R3** another CTI
above R2. The three curves stack a margin apart:

```plot
{"title": "Case study: three coordinated relays, each a CTI apart", "xLabel": "current (multiples of pickup)", "yLabel": "trip time (s)", "xRange": [1.3, 12], "yRange": [0, 10], "functions": [{"expr": "1.6/(x^1 - 1)", "label": "R1 primary", "color": "#16a34a"}, {"expr": "1.6/(x^1 - 1) + 0.3 + 1.6/x", "label": "R2 backup", "color": "#2563eb"}, {"expr": "1.6/(x^1 - 1) + 0.6 + 3.2/x", "label": "R3 backup", "color": "#dc2626"}]}
```

## Step 4 — verify

Check the margin at **every** common fault current, not just one point — CT
saturation and curve crossover can erode the CTI at high currents. Confirm the
furthest relay still clears within the equipment's **damage curve** and the
breaker **interrupting rating** covers the highest fault level.

```mermaid
flowchart LR
  SRC["source"] --> R3["R3 (slowest, backup)"]
  R3 --> R2["R2 (backup)"]
  R2 --> R1["R1 (primary, fastest)"]
  R1 --> F(("fault / load"))
  R1 -. "clears first" .-> F
  R2 -. "+1 CTI" .-> F
  R3 -. "+2 CTI" .-> F
```

The same march-from-the-end logic scales to meshed networks (with directional and
distance relays) — but the principle never changes: **the relay nearest the fault
trips first; every other relay waits its coordination margin as backup.**

**Next:** test what you've learned.
