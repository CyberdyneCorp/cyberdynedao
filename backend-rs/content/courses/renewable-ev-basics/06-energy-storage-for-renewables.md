# Energy storage for renewables

Because sun and wind are variable, we need to **move energy in time** — store the
midday solar surplus for the evening peak. The dominant technology is the
**lithium-ion battery**.

**The vocabulary**
- **Capacity** — energy a pack holds, in **kilowatt-hours (kWh)**. A home pack is
  $\sim$10 kWh; an EV pack 40–100 kWh.
- **Power** — how fast it charges/discharges, in **kilowatts (kW)**.
- **C-rate** — power relative to capacity. A **1C** rate empties a pack in 1 hour;
  **2C** in half an hour; **0.5C** in two hours. So $\text{power} = C\text{-rate}
  \times \text{capacity}$.
- **State of charge (SoC)** — fraction of capacity remaining, 0–100%.

**Discharge behaviour.** As you draw energy, SoC falls roughly linearly with time
at a constant load, while terminal **voltage** sags — gently across the middle,
then steeply near empty. Below is SoC over time at a 0.5C discharge (full in
2 hours):

```plot
{"title": "Battery state of charge during a 0.5C discharge", "xLabel": "time (hours)", "yLabel": "state of charge (%)", "xRange": [0, 2], "yRange": [0, 100], "functions": [{"expr": "100 - 50*x", "label": "SoC(t) at 0.5C", "color": "#16a34a"}], "points": [{"x": 0, "y": 100, "label": "full", "color": "#2563eb", "size": 6}, {"x": 2, "y": 0, "label": "empty (2 h)", "color": "#dc2626", "size": 6}]}
```

Two more numbers matter: **round-trip efficiency** ($\sim$90% — you lose ~10% in
and out) and **cycle life** (how many charge/discharge cycles before the pack
fades). Both are central to the EV and storage economics later in the track.

**Next:** how stored DC energy actually reaches the AC grid.
