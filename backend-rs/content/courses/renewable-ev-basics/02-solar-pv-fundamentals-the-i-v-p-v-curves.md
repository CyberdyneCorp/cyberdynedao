# Solar PV fundamentals: the I-V & P-V curves

A **photovoltaic (PV) cell** is a semiconductor diode: photons knock electrons
loose, and the junction sweeps them into a current. A cell makes about $0.6$ V;
wire many in series into a **module**, modules into **strings**, strings into an
**array**.

**The I-V curve.** A PV module is characterised by how its current $I$ varies
with terminal voltage $V$. At a short circuit it delivers the **short-circuit
current** $I_{sc}$; at open circuit, zero current at the **open-circuit voltage**
$V_{oc}$. Between them the current is roughly flat then collapses near $V_{oc}$:

```plot
{"title": "PV module I-V curve (current vs voltage)", "xLabel": "voltage V (V)", "yLabel": "current I (A)", "xRange": [0, 40], "yRange": [0, 9], "functions": [{"expr": "8 - 8*exp((x-37)/3)", "label": "I(V)", "color": "#2563eb"}], "points": [{"x": 0, "y": 8, "label": "I_sc (short circuit)", "color": "#16a34a", "size": 6}, {"x": 37, "y": 0, "label": "V_oc (open circuit)", "color": "#dc2626", "size": 6}, {"x": 30, "y": 7.1, "label": "MPP", "color": "#f59e0b", "size": 7}]}
```

**The P-V curve.** Power is $P = V \times I$. It is zero at both ends (no voltage,
or no current) and peaks in between at the **maximum power point (MPP)**:

```plot
{"title": "PV module P-V curve — the maximum power point", "xLabel": "voltage V (V)", "yLabel": "power P (W)", "xRange": [0, 40], "yRange": [0, 250], "functions": [{"expr": "x*(8 - 8*exp((x-37)/3))", "label": "P(V) = V·I(V)", "color": "#7c3aed"}], "points": [{"x": 30, "y": 213, "label": "MPP (P_max ≈ 213 W)", "color": "#f59e0b", "size": 7}]}
```

The MPP voltage $V_{mp}$ and current $I_{mp}$ give the rated power; the ratio
$P_{mp}/(V_{oc} I_{sc})$ is the **fill factor**. Both curves shift with sunlight
and temperature, so operating *exactly* at the MPP needs active tracking —
**MPPT**, the subject of the Intermediate course.

**Next:** the wind side of the picture.
