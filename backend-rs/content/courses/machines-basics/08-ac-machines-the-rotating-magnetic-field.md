# AC machines & the rotating magnetic field

Here is the idea that makes every AC motor turn, and the reason three-phase is so
elegant: feed three coils placed 120 degrees apart in space with three currents
120 degrees apart in time, and their combined magnetic field becomes a **rotating
magnetic field** of constant magnitude that sweeps around the stator - a
spinning magnet with no moving parts.

## Synchronous speed

The field rotates at the **synchronous speed**, set only by the supply frequency
$f$ and the number of pole pairs $p$:

$$n_s = \frac{120 f}{P}\;\text{(rpm)}, \qquad \omega_s = \frac{2\pi f}{p}.$$

A 2-pole, 50 Hz motor spins its field at 3000 rpm; a 4-pole at 1500 rpm. Slide
the pole count and watch synchronous speed step down:

```plot
{"title": "Synchronous speed ns = 120 f / P at 50 Hz (slide poles)", "xLabel": "frequency f (Hz)", "yLabel": "synchronous speed (rpm)", "xRange": [0, 60], "yRange": [0, 3800], "grid": true, "controls": [{"name": "P", "range": [2, 8], "value": 4, "label": "number of poles P"}], "functions": [{"expr": "120*x/P", "label": "ns (rpm)"}]}
```

## Watching the field rotate

The resultant field is the vector sum of three pulsating coil fields. Press Play:
the tip of the resultant field vector traces a circle at synchronous speed, even
though each coil only pushes back and forth along its own axis.

```plot
{"title": "Three pulsating fields sum to one rotating field vector", "xLabel": "field x", "yLabel": "field y", "xRange": [-1.6, 1.6], "yRange": [-1.6, 1.6], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "rotation angle"}, "parametric": [{"x": "1.5*cos(t)", "y": "1.5*sin(t)", "range": [0, 6.2832], "label": "tip locus", "color": "#94a3b8"}], "points": [{"xExpr": "1.5*cos(t)", "yExpr": "1.5*sin(t)", "label": "resultant field", "color": "#dc2626", "size": 7, "trail": true}]}
```

## The two great AC families

- **Induction (asynchronous) motor** - the rotating field *induces* current in the
  rotor (no electrical connection to it). The rotor chases the field but never
  quite catches it; the lag is **slip**. Rugged, cheap, everywhere.
- **Synchronous motor** - the rotor is itself a magnet (permanent or DC-excited)
  and **locks** to the rotating field, turning at exactly $n_s$. Used in
  generators (every power plant), precise drives, and as PMSMs in EVs.

```mermaid
flowchart LR
  SUP["3-phase supply"] --> ST["stator coils (120 deg apart)"]
  ST --> RF["rotating magnetic field at ns"]
  RF --> ROT["rotor follows the field"]
  ROT --> SHAFT["shaft torque"]
```

```matlab
f = 50; P = 4;
ns = 120*f/P;                    % 1500 rpm synchronous speed
ws = 2*pi*f/(P/2);               % rad/s
```

```python
import numpy as np
f, P = 50, 4
ns = 120*f/P                     # 1500 rpm
ws = 2*np.pi*f/(P/2)             # rad/s
```

> **Real-world insight:** Nikola Tesla's rotating-field induction motor (1888)
> beat brushed DC for industry precisely because it has **no brushes or
> commutator** to wear - the rotor needs no electrical contact at all.

**Next:** put the DC-motor equations to work in code.
