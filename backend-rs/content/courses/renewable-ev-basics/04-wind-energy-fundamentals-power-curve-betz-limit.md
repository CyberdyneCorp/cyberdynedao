# Wind energy fundamentals: power curve & Betz limit

The kinetic power in wind passing through a rotor of swept area $A$ at wind speed
$v$ is

$$P_{wind} = \tfrac12\,\rho\,A\,v^3.$$

The **cubic** dependence on $v$ is the whole story: double the wind, get **eight
times** the power. That is why turbine siting obsesses over wind speed.

**The Betz limit.** No turbine can capture all of it — slowing the air too much
would block the flow. **Betz's law** caps the fraction any rotor can extract at

$$C_{p,\max} = \tfrac{16}{27} \approx 0.593.$$

Real turbines reach a power coefficient $C_p$ of about $0.45$–$0.50$.

**The power curve.** A turbine's real output vs wind speed has four regions:
below **cut-in** ($\approx$ 3 m/s) it makes nothing; then output rises steeply
(the cubic law); at **rated** speed it flattens to the generator's limit; above
**cut-out** ($\approx$ 25 m/s) it shuts down to protect itself.

```plot
{"title": "Wind turbine power curve (output vs wind speed)", "xLabel": "wind speed v (m/s)", "yLabel": "power output (kW)", "xRange": [0, 30], "yRange": [0, 2200], "functions": [{"expr": "2000/(1 + exp(-(x-8)*0.8)) - 2000/(1+exp(8*0.8))", "label": "P(v)", "color": "#0891b2"}], "points": [{"x": 3, "y": 0, "label": "cut-in", "color": "#16a34a", "size": 6}, {"x": 12, "y": 1960, "label": "rated", "color": "#f59e0b", "size": 6}, {"x": 25, "y": 2000, "label": "cut-out", "color": "#dc2626", "size": 6}]}
```

So a turbine spends much of its life **rated-limited** (flat top) or idle (calm
or storm). The next lesson explains why that variability forces us to store
energy.

**Next:** storing renewable energy.
