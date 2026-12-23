# DC machines: construction, back-EMF & torque-speed

The **DC machine** is the easiest motor to understand and still everywhere:
toys, car windows, cordless tools, and (as a model) the starting point for all
motor control. Current in the **armature** windings, sitting in the field of the
**stator** magnets, feels a force - and a **commutator** keeps that force always
pushing the rotor the same way.

## The two defining equations

A DC machine obeys two linear laws tied by the same machine constant $k$:

$$T = k\,\Phi\,I_a \quad(\text{torque}), \qquad E = k\,\Phi\,\omega \quad(\text{back-EMF}).$$

As the motor spins it generates a **back-EMF** $E$ that opposes the supply
(Lenz again). The armature circuit is just $V = E + I_a R_a$, so the current is
$I_a = (V - E)/R_a = (V - k\Phi\omega)/R_a$.

## The torque-speed curve

Combine the two and you get the hallmark DC-motor characteristic - a **straight
line**: highest torque at standstill (**stall**), falling linearly to zero torque
at **no-load speed** $\omega_0 = V/(k\Phi)$. Slide the supply voltage and watch
the whole line shift (this is exactly how you control speed):

```plot
{"title": "DC motor torque-speed line shifts with armature voltage (slide V)", "xLabel": "speed (rad/s)", "yLabel": "torque (N.m)", "xRange": [0, 320], "yRange": [0, 3.5], "grid": true, "controls": [{"name": "V", "range": [6, 24], "value": 24, "label": "armature voltage V (V)"}], "functions": [{"expr": "max(0, (V - 0.075*x)*0.075/0.6)", "label": "T = kPhi(V - kPhi*w)/Ra"}]}
```

## Construction and commutation

```mermaid
flowchart LR
  SUP["DC supply"] --> BR["brushes"]
  BR --> COM["commutator (rotating switch)"]
  COM --> ARM["armature windings (rotor)"]
  FLD["field magnets (stator)"] --> ARM
  ARM --> TRQ["torque on shaft"]
```

The **commutator + brushes** mechanically reverse the armature current twice per
revolution so torque never reverses. It is also the DC motor's weakness: brushes
**wear**, **spark**, and limit speed - which is why brushless and AC machines
took over for demanding jobs.

```matlab
V = 24; Ra = 0.6; kPhi = 0.075;   % machine constants
w = 0:1:320;
Ia = (V - kPhi.*w)/Ra;            % armature current
T  = kPhi*Ia;                     % torque-speed line
```

```python
import numpy as np
V, Ra, kPhi = 24, 0.6, 0.075
w = np.arange(0, 320)
Ia = (V - kPhi*w)/Ra              # armature current
T = kPhi*Ia                       # torque-speed line
```

> **Real-world insight:** at the instant you switch on, $\omega = 0$ so there is
> no back-EMF and the **stall current** $V/R_a$ can be enormous - that inrush is
> why power tools dim the lights and why drives **ramp** the voltage up.

**Next:** moving energy without motion - transformers.
