# Field-oriented control (FOC) in depth

**Field-oriented control** (vector control) makes an AC machine behave like the
ideal DC motor: two independent knobs - one for **flux**, one for **torque** -
regulated as smooth DC quantities. It is the control method inside virtually every
EV, robot joint, and high-performance servo.

## The core idea

Recall from the Intermediate course: transform the three phase currents into the
rotor-aligned **d-q** frame, where

- **$i_d$** controls **flux** (set to zero for a PMSM below base speed - magnets
  already supply the flux),
- **$i_q$** controls **torque**: $T \approx k\,i_q$.

So you regulate $i_d$ and $i_q$ to references with simple PI loops, then transform
back to three-phase voltages for the PWM. Torque is now a clean, linear command.

## The full FOC loop

```mermaid
flowchart LR
  REF["iq* (torque), id* (flux)"] --> PI["d-q PI current loops"]
  FB["measured ia,ib,ic"] --> CP["Clarke + Park (theta)"] --> PI
  PI --> IPARK["inverse Park + inverse Clarke"]
  IPARK --> SVPWM["SVPWM"] --> INV["inverter"] --> M["motor"]
  M --> ENC["encoder -> theta"] --> CP
  ENC --> IPARK
```

The sequence every PWM cycle (tens of microseconds): **measure** currents and
angle, **Clarke + Park** to $i_d, i_q$, run two **PI** controllers, **inverse
Park/Clarke** to voltages, **SVPWM** to gate signals.

## d-q decoupling

The d and q axes are not quite independent: a rotating motor cross-couples them
through the **speed EMF** terms $\omega L i$. FOC adds **decoupling
feedforward** so the two PI loops act independently:

$$v_d = v_{d,PI} - \omega L_q i_q, \qquad v_q = v_{q,PI} + \omega(L_d i_d + \psi_{pm}).$$

A well-tuned $i_q$ loop tracks a torque step almost instantly. Slide the PI gain
and watch the closed-loop current response speed up (and risk overshoot if too
high):

```plot
{"title": "FOC iq current loop step response (slide loop bandwidth)", "xLabel": "time (ms)", "yLabel": "iq / iq*", "xRange": [0, 5], "yRange": [0, 1.4], "grid": true, "controls": [{"name": "bw", "range": [0.5, 4], "value": 1.5, "label": "loop bandwidth (relative)"}], "functions": [{"expr": "1 - exp(-bw*x)*cos(1.5*bw*x)", "label": "iq response", "color": "#dc2626"}]}
```

## Field weakening with FOC

Above base speed there is no voltage headroom left, so you drive **negative
$i_d$** to weaken the magnet flux and keep extending speed at constant power -
exactly how an EV reaches highway speed.

```matlab
% inner torque command -> q-axis current reference (PMSM, id*=0)
kt = 0.12; T_ref = 4.0;
iq_ref = T_ref/kt;               % ~33 A
id_ref = 0;                      % below base speed
```

```python
kt, T_ref = 0.12, 4.0
iq_ref = T_ref/kt                # ~33 A
id_ref = 0                       # below base speed
```

> **Real-world insight:** FOC is why a modern EV delivers instant, jerk-free
> torque from zero rpm and why robot arms can be both fast and precise - the same
> Clarke/Park/PI recipe scales from a tiny gimbal motor to a 200 kW traction drive.

**Next:** doing FOC without a position sensor - observers.
