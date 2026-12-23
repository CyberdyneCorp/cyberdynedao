# Synchronous machines & PMSM: excitation, generators & V-curves

A **synchronous machine** has a rotor that is itself a magnet - either an
electromagnet fed DC through slip rings (**wound-field**) or permanent magnets
(**PMSM**). It **locks** to the rotating stator field and turns at exactly the
synchronous speed, no slip.

## Generators: the backbone of the grid

Nearly all the world's electricity comes from synchronous **generators**: a
turbine (steam, gas, hydro, wind) spins the magnet rotor, and Faraday's law makes
three-phase voltage in the stator. Their **frequency is locked to shaft speed**,
which is why the grid is held at a tight 50/60 Hz.

## The torque/power angle

A synchronous machine develops torque in proportion to the **sine of the load
angle** $\delta$ between the rotor and the stator field:

$$P = \frac{V E}{X_s}\sin\delta.$$

It pulls hardest at $\delta = 90^\circ$; push past that and it loses
synchronism (**pole slip**). Slide the internal EMF and watch the power-angle
curve grow:

```plot
{"title": "Synchronous power-angle curve P = (V*E/Xs) sin(delta) (slide E)", "xLabel": "load angle delta (rad)", "yLabel": "power (p.u.)", "xRange": [0, 3.1416], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "E", "range": [0.8, 2], "value": 1.2, "label": "internal EMF E (p.u.)"}], "functions": [{"expr": "E*sin(x)", "label": "P(delta), peak at 90 deg"}]}
```

## Excitation and the V-curves

A synchronous machine has a unique trick: by adjusting **field excitation** you
control its **power factor** independently of its mechanical load. Under-excited
it draws lagging (inductive) current; over-excited it supplies leading
(capacitive) current. Plotting stator current vs field current at fixed power
gives the famous **V-curves** - a family of V shapes, each bottoming out at unity
power factor. Slide the load:

```plot
{"title": "Synchronous V-curves: stator current vs field current (slide load)", "xLabel": "field (excitation) current (p.u.)", "yLabel": "stator current (p.u.)", "xRange": [0.2, 2], "yRange": [0, 2], "grid": true, "controls": [{"name": "Pload", "range": [0.3, 1], "value": 0.6, "label": "mechanical load (p.u.)"}], "functions": [{"expr": "sqrt(Pload*Pload + (x - 1)*(x - 1))", "label": "stator current (V-curve)"}]}
```

Over-excited synchronous machines spinning with no load are used as **synchronous
condensers** to pump reactive power into the grid for voltage support.

```mermaid
flowchart LR
  TURB["turbine / prime mover"] --> ROT["magnet rotor"]
  DC["DC field excitation"] --> ROT
  ROT --> STAT["stator: 3-phase EMF"]
  STAT --> GRID["grid (locked frequency)"]
```

```matlab
V = 1.0; E = 1.2; Xs = 0.8; delta = deg2rad(30);
P = (V*E/Xs)*sin(delta);          % power-angle relation (p.u.)
```

```python
import numpy as np
V, E, Xs, delta = 1.0, 1.2, 0.8, np.deg2rad(30)
P = (V*E/Xs)*np.sin(delta)        # power-angle relation (p.u.)
```

> **Real-world insight:** the PMSM - a synchronous machine with magnet rotor - is
> the motor in most **electric vehicles** (Tesla rear drive, Nissan Leaf) and
> high-end robots, because magnets give the best torque density and efficiency.

**Next:** the math that lets us control these fields - space vectors.
