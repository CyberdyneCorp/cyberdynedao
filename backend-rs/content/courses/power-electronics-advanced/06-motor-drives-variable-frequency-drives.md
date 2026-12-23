# Motor drives & variable-frequency drives

The largest use of power electronics by far is **driving motors** - which
consume roughly **half of all the world's electricity**. A **variable-frequency
drive (VFD)** lets an AC motor run at any speed efficiently, replacing wasteful
throttling (valves, dampers) and saving enormous energy in pumps, fans, HVAC, and
industry.

```mermaid
flowchart LR
  AC["AC mains"] --> RECT["rectifier"] --> BUS["DC bus + cap"]
  BUS --> INV["inverter (SPWM/SVPWM)"]
  INV --> MOTOR["AC motor (variable speed)"]
  SENSE["speed / current feedback"] --> CTRL["control"] --> INV
```

It's the **AC -> DC -> AC** chain: rectify the mains to a DC bus, then invert it
to **adjustable frequency and voltage**.

## V/f vs field-oriented control

- **V/f (scalar) control** - keep voltage proportional to frequency to hold the
  motor's magnetic flux roughly constant. Simple, open-loop, fine for pumps/fans.
- **Field-oriented control (FOC / vector control)** - mathematically decouple the
  motor's torque-producing and flux-producing currents (via the Park/Clarke
  transforms) and control them independently, like a DC motor. Gives precise
  torque and dynamic response - the standard for EVs, robotics, and servos.

FOC closes fast **current loops** (the Control track again) inside a speed loop,
all running on the inverter's PWM.

## Regeneration

Because the bridge is bidirectional, a motor being slowed can **feed energy
back** - regenerative braking in EVs returns energy to the battery instead of
burning it in friction brakes.

```matlab
f = 30; V_rated = 400; f_rated = 50;
V = V_rated*f/f_rated;          % V/f control: scale voltage with frequency
```

```python
f, V_rated, f_rated = 30, 400, 50
V = V_rated*f/f_rated           # V/f control
```

> **Practical insight:** a VFD is often the single biggest energy saver in a
> facility - fan/pump power scales with the **cube** of speed, so a small speed
> reduction saves a lot. V/f for simple loads, FOC when you need torque control
> and dynamics.

**Next:** the devices and physics that set the limits.
