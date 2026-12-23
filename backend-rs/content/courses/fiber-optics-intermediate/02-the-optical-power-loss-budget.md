# The optical power & loss budget

A link works only if the receiver still gets *more* power than its sensitivity.
The **power budget** is plain bookkeeping, all in **decibels** so losses simply
add:

$$P_{rx} = P_{tx} - \alpha L - L_{conn} - L_{splice} - M,$$

where $P_{tx}$ is launched power (dBm), $\alpha L$ the fiber loss, the connector and
splice terms account for joints, and $M$ is a **safety margin** (often $3$–$6\,$dB)
for ageing and repairs. The link is feasible when $P_{rx} \ge$ **receiver
sensitivity**.

The available **link margin** is $P_{tx} - \text{sensitivity}$; everything else
eats into it. Below, received power falls linearly (in dB) with distance until it
crosses the sensitivity floor — that crossing is your maximum loss-limited reach:

```plot
{"title": "Power budget: received power vs distance", "xLabel": "distance (km)", "yLabel": "power (dBm)", "xRange": [0, 140], "yRange": [-40, 5], "functions": [{"expr": "0 - 0.22*x - 2", "label": "received power (0 dBm launch)", "color": "#2563eb"}, {"expr": "-28", "label": "receiver sensitivity", "color": "#dc2626"}], "points": [{"x": 118, "y": -28, "label": "max loss-limited reach ≈ 118 km", "color": "#16a34a", "size": 6}]}
```

In practice you tabulate every term, sum the losses, subtract from launch power,
and confirm a positive margin. If not: launch more power, use lower-loss fiber,
fewer connectors, a more sensitive receiver — or add an amplifier (Advanced).

**Next:** when *dispersion*, not power, is what runs out.
