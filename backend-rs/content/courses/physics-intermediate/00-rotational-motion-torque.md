# Rotational motion & torque

Every linear idea has a rotational twin — just swap the symbols.

| Linear | Rotational |
|--------|------------|
| position $x$ | angle $\theta$ |
| velocity $v = \dot{x}$ | angular velocity $\omega = \dot{\theta}$ |
| acceleration $a$ | angular accel $\alpha = \dot{\omega}$ |
| mass $m$ | moment of inertia $I$ |
| force $F$ | torque $\tau$ |
| $F = ma$ | $\tau = I\alpha$ |

## Torque

**Torque** is the rotational push: $\vec{\tau} = \vec{r} \times \vec{F}$ —
force times lever arm. A rotor at distance $l$ from the centre producing thrust
$T$ creates a torque $\tau = l\,T$ that rolls/pitches the craft.

Its size is $\tau = r\,F\sin\varphi$: it grows with the **lever arm** and with
how **perpendicular** the push is. Lengthen the wrench or push at $90°$ and the
same hand force turns a much tighter bolt — try it:

```plot
{"title": "Torque = r × F: why a longer wrench helps", "equal": true, "xRange": [-0.5, 3], "yRange": [-1.8, 1.8], "controls": [{"name": "L", "range": [0.5, 2.5], "value": 1.5, "label": "lever arm L (m)"}, {"name": "ang", "range": [0, 180], "value": 90, "label": "force angle φ (°)"}], "vectors": [{"xExpr": "L", "y": 0, "from": [0, 0], "label": "lever r", "color": "#6b7280"}, {"fromExpr": ["L", "0"], "xExpr": "L + 0.9*cos(rad(ang))", "yExpr": "0.9*sin(rad(ang))", "label": "force F", "color": "#dc2626"}]}
```

A door handle sits far from the hinge for the same reason — push near the hinge
($r$ small) and it barely opens.

## Moment of inertia

$I$ is rotational "mass" — how hard it is to spin something. It depends on how
mass is distributed: $I = \sum m_i r_i^2$. Mass far from the axis (long arms)
means large $I$, sluggish rotation.

## Angular momentum

$\vec{L} = I\vec{\omega}$, and $\vec{\tau} = \dfrac{d\vec{L}}{dt}$. With no
torque, $\vec{L}$ is conserved — why a spinning rotor resists tilting
(gyroscopic stiffness), a real effect in drones.

**Next:** oscillations and the calculus tools dynamics needs.
