# Renewable integration & grid stability

A conventional grid is stabilised by the **inertia** of large spinning generators:
their rotating mass resists frequency change, buying seconds for controls to react.
The **swing equation** says the rate of frequency change after a loss of generation
is

$$\frac{df}{dt} = \frac{f_0}{2H}\,\Delta P,$$

where $H$ is the system inertia constant. Wind and solar connect through
**inverters** and contribute **no natural inertia**, so as their share grows, $H$
falls and frequency dives faster after a disturbance — a steeper, more dangerous
**RoCoF** (rate of change of frequency).

Lower inertia means a faster, deeper frequency drop for the same generation loss —
compare a high-$H$ and low-$H$ system after a trip at $t=0$:

```plot
{"title": "Frequency dip after a generation trip: high vs low inertia", "xLabel": "time after trip (s)", "yLabel": "frequency (Hz)", "xRange": [0, 12], "yRange": [49, 50.2], "grid": true, "functions": [{"expr": "50 - 0.4*exp(-0.3*x)*(1-exp(-1.5*x))*3", "label": "high inertia", "color": "#2563eb"}, {"expr": "50 - 0.8*exp(-0.3*x)*(1-exp(-2.5*x))*3", "label": "low inertia", "color": "#dc2626"}]}
```

The fixes: **synthetic / virtual inertia** and **fast frequency response** from
batteries and grid-forming inverters, **synchronous condensers** (spinning mass
with no fuel), and **grid-forming control** that sets voltage and frequency rather
than chasing them. Maintaining stability with high renewables is the defining
challenge of the modern grid.

**Next:** managing demand and the markets that price all this.
