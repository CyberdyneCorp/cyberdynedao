# Regenerative braking & four-quadrant operation

A drive is not limited to motoring forward. Plot **torque vs speed** and you get
**four quadrants** - and a good drive can operate in all of them, including
**recovering** energy instead of wasting it.

## The four quadrants

| Quadrant | Speed | Torque | Power flow | Mode |
|----------|-------|--------|------------|------|
| **I** | + | + | to motor | forward motoring |
| **II** | + | - | from motor | forward braking (regen) |
| **III** | - | - | to motor | reverse motoring |
| **IV** | - | + | from motor | reverse braking (regen) |

In quadrants I and III the machine is a **motor** (power flows in); in II and IV
it is a **generator** - braking torque opposes motion and power flows **back to
the DC bus**.

```plot
{"title": "Four-quadrant torque-speed plane (Play traces a drive cycle)", "xLabel": "speed", "yLabel": "torque", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "drive cycle"}, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "operating locus", "color": "#94a3b8"}], "points": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "label": "operating point", "color": "#dc2626", "size": 7, "trail": true}]}
```

As the operating point sweeps the circle it passes through motoring (top-right),
regen braking (bottom-right), reverse motoring (bottom-left) and reverse regen
(top-left) - a complete EV acceleration-and-braking cycle.

## How regen works

To brake, the controller commands **negative $i_q$** (negative torque). The
machine now generates: current flows back through the inverter (its diodes/
synchronous switches act as a rectifier) and **charges the DC bus / battery**. The
braking energy that a friction brake would burn as heat is recovered.

```mermaid
stateDiagram-v2
  [*] --> Motoring
  Motoring --> Regen: command negative torque
  Regen --> Motoring: command positive torque
  Regen --> ChargeBus: energy to DC bus
  ChargeBus --> Battery: if SOC allows
  ChargeBus --> Chopper: else dump in brake resistor
```

## What if the bus cannot absorb it?

A battery can soak up regen (up to its charge limit); a grid-tied drive can push
it back to the grid (an **active front end**). But a simple diode-rectifier drive
**cannot** send power back - so the bus voltage would climb dangerously. The fix
is a **braking chopper + resistor** that dumps the excess as heat.

```matlab
% regen power available when braking
T = -8; w = 200;                 % negative torque, positive speed (quadrant II)
P = T*w;                         % negative -> power returned to the bus (W)
```

```python
T, w = -8, 200                   # quadrant II: braking
P = T*w                          # negative -> power back to the bus
```

> **Real-world insight:** regenerative braking extends EV range 10-25% in city
> driving and is why **trains, elevators, and cranes** feed energy back when
> descending or decelerating instead of cooking brake resistors.

**Next:** put a d-q current controller together in code.
