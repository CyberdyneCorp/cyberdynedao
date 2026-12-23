# Thermal modeling & management

Temperature controls everything: resistance, capacity, aging, and safety. A
serious BMS runs a **thermal model** alongside the electrical one - together an
**electro-thermal model** - because the two feed each other (heat raises
resistance, resistance generates heat).

## Heat generation

A cell generates heat from two sources:

$$\dot{Q}_{gen} = \underbrace{I^2 R_0}_{\text{irreversible (Joule)}} \; + \; \underbrace{I\,T\,\frac{dU}{dT}}_{\text{reversible (entropic)}}.$$

The **irreversible** $I^2 R_0$ term dominates at high current; the **reversible**
entropic term can heat or cool depending on direction and is why a cell's heat
isn't perfectly symmetric in charge vs discharge.

## The lumped thermal model

Treat the cell as one thermal mass $m c_p$ losing heat to coolant at rate
$h A$ (Newton cooling):

$$m\,c_p\,\frac{dT}{dt} = I^2 R_0 - h A\,(T - T_{coolant}).$$

It is the same first-order ODE as an RC circuit: temperature rises toward a
steady value with a thermal time constant. Press Play to watch a cell heat up
under load and settle:

```plot
{"title": "Cell temperature rise under load (slide cooling strength)", "xLabel": "time (minutes)", "yLabel": "temperature rise above coolant (C)", "xRange": [0, 60], "yRange": [0, 40], "grid": true, "controls": [{"name": "hA", "range": [0.2, 1.5], "value": 0.6, "label": "cooling coefficient hA"}], "animate": {"param": "t", "range": [0, 60], "label": "time (min)"}, "functions": [{"expr": "(20/hA)*(1 - exp(-hA*x/10))", "label": "dT(t)"}], "points": [{"xExpr": "t", "yExpr": "(20/hA)*(1 - exp(-hA*t/10))", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

Stronger cooling (higher $hA$) both **lowers** the steady temperature and reaches
it faster.

## Managing it across the pack

```mermaid
flowchart LR
  GEN["I^2 R0 + entropic heat"] --> CELL["cell mass (m cp)"]
  CELL --> COOL["cooling: air / liquid cold plate"]
  COOL --> LOOP["chiller / radiator / heater"]
  LOOP --> CTRL["thermal controller: keep 15-35 C, uniform"]
```

Real packs **heat** in winter (to allow charging without lithium plating) and
**cool** in summer and during fast charge. The control target is not just average
temperature but **uniformity** - cell-to-cell spread under a few degrees - so the
pack ages evenly.

```matlab
m = 0.045; cp = 900; R0 = 0.03; hA = 0.4; Tcool = 25;  % SI
I = 8; T = 25; dt = 1;
dT = (I^2*R0 - hA*(T - Tcool))/(m*cp);    % dT/dt (C/s)
T = T + dT*dt;
```

```python
m, cp, R0, hA, Tcool = 0.045, 900, 0.03, 0.4, 25   # SI
I, T, dt = 8, 25, 1
dT = (I**2*R0 - hA*(T - Tcool))/(m*cp)     # dT/dt (C/s)
T = T + dT*dt
```

> **Practical insight:** fast charging is fundamentally a thermal problem - the
> heat is $I^2 R_0$ and $I$ is huge. The charge rate you can sustain is usually
> set by how fast you can pull heat out, not by the chemistry's ceiling.

**Next:** charging strategies and their tradeoffs.
