
# Gear trains and the train value

Gears transmit rotation at a fixed **speed ratio** set by tooth counts. For a
single mesh, conjugate (involute) teeth give a constant velocity ratio. The
**gear ratio** between driver (pinion, $N_2$ teeth) and driven gear ($N_3$ teeth)
is

$$\frac{\omega_3}{\omega_2} = -\frac{N_2}{N_3}$$

(the minus sign is the reversed sense for external gears). For a **simple train**
(one gear per shaft) the idlers cancel: the overall ratio depends only on the
first and last gears. For a **compound train** (two gears keyed to a shaft) the
**train value** multiplies the meshes:

$$e = \frac{\text{product of driver teeth}}{\text{product of driven teeth}}$$

```mermaid
flowchart LR
  IN["Input shaft"] --> G2["Pinion N2"]
  G2 --> G3["Gear N3 (+ N3' compound)"]
  G3 --> G4["Gear N4"]
  G4 --> OUT["Output shaft - overall e"]
```

For an **epicyclic (planetary)** train, gears move on a rotating carrier, so use
the **formula method** (relative to the carrier):

$$\frac{\omega_{last} - \omega_{carrier}}{\omega_{first} - \omega_{carrier}} = e$$

This single equation, plus the known input speeds, solves the planetary's output
— the basis of automatic transmissions and large reduction drives. Output speed
falls inversely with overall ratio:

```plot
{"title": "Output speed vs overall gear ratio (fixed input)", "xLabel": "overall ratio", "yLabel": "output speed (rpm)", "xRange": [1, 10], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "1000/x", "label": "n_out = n_in / ratio", "color": "#16a34a"}]}
```

**Next:** check your command of analytical kinematics, cams and gears.
