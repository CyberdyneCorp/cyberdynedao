# EV traction motor & drive optimisation

An EV motor does not run at one operating point — it spans a 2-D map of **torque
vs speed**, and its **efficiency** changes across that map. The traction
inverter's job is to operate the motor where it wastes the least energy.

**Two regions.** Below **base speed** the motor delivers **constant torque** (the
flat launch feel), limited by current. Above it, the inverter runs out of voltage
headroom and enters **field weakening** — trading torque for speed at **constant
power**.

**The efficiency map.** Plotted over torque and speed, efficiency forms islands:
a broad high-efficiency plateau (often 95%+ for a PMSM) with losses rising at low
load (fixed losses dominate), very high torque (copper / $I^2R$ losses) and very
high speed (iron and switching losses). Here is a **slice at fixed torque** —
efficiency vs speed:

```plot
{"title": "Motor efficiency vs speed (slice of the efficiency map)", "xLabel": "motor speed (% of max)", "yLabel": "efficiency (%)", "xRange": [5, 100], "yRange": [60, 100], "functions": [{"expr": "97 - 600/x - 0.0015*x^2", "label": "η(speed) at mid torque", "color": "#16a34a"}], "points": [{"x": 45, "y": 93.4, "label": "peak-efficiency island", "color": "#f59e0b", "size": 7}, {"x": 10, "y": 36, "label": "low-load losses dominate", "color": "#dc2626", "size": 6}]}
```

**Optimising the drive.** **Field-oriented control** sets the current angle for
**maximum torque per amp (MTPA)** below base speed and minimum loss in field
weakening. Gear ratio, motor type and inverter switching strategy are all chosen
to keep the *common* driving points (cruising, gentle acceleration) inside that
high-efficiency island — directly extending range. Losses that escape as heat
lead straight into the next topic.

**Next:** keeping batteries and drives cool.
