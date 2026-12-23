# Case study: a smart-grid / power-quality deployment

A mid-size utility feeds an **industrial park** (many variable-speed drives) plus a
growing cluster of **rooftop solar** down a long rural feeder. Three problems
appear at once:

1. **Harmonics** — the drives push voltage THD past the IEEE 519 5% limit at the
   point of common coupling, overheating a transformer.
2. **Voltage rise & sags** — midday solar pushes feeder voltage *above* limits; a
   motor start at the factory causes sags that trip a sensitive line.
3. **Evening ramp** — when solar fades, demand ramps hard and the feeder voltage
   sags at the far end.

The integrated fix:

- An **active power filter** at the industrial park cancels the 5th/7th harmonics,
  pulling THD back under 5%.
- A **STATCOM** provides fast $Q$ — absorbing vars at midday (taming the solar
  voltage rise) and supplying them during motor starts and the evening ramp.
- A **battery + DERMS** charges on midday solar and discharges into the evening
  peak, flattening the net load curve and deferring a feeder upgrade.
- **Smart inverters** (IEEE 1547) on the solar provide volt-var support and ride
  through disturbances instead of tripping.
- **PMUs and AMI** confirm the result: THD, voltage profile and the flattened load
  curve are all now in spec.

The net load curve before and after the battery + DSM intervention — the evening
peak is shaved and the midday excess absorbed:

```plot
{"title": "Net load before vs after storage + demand-side management", "xLabel": "hour of day", "yLabel": "net demand (GW)", "xRange": [0, 24], "yRange": [0, 12], "grid": true, "functions": [{"expr": "6 + 3*exp(-(x-8)^2/4) + 4*exp(-(x-19)^2/6) - 5*exp(-(x-13)^2/8)", "label": "before (raw net load)", "color": "#dc2626"}, {"expr": "6.5 + 1.5*exp(-(x-8)^2/4) + 2*exp(-(x-19)^2/6) - 1.5*exp(-(x-13)^2/8)", "label": "after (storage + DSM)", "color": "#2563eb"}]}
```

The lesson: **no single device fixes a modern feeder** — power quality, hosting
capacity and economics are solved together with filters, FACTS, storage, smart
inverters and data.

**Next:** test what you've learned.
