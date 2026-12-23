# Fixed-wing dynamics, GNC & sim-to-real

We close the track by widening the lens: a brief look at **fixed-wing** flight (a
different way to make lift), the **GNC** stack that ties everything together, and the
**sim-to-real** gap that separates a working simulation from a flying robot.

**Fixed-wing flight dynamics — the four forces.** A fixed-wing UAV gets lift from a
**wing** moving through the air, balancing **four forces**:

- **Lift `L`** — perpendicular to airflow, `L = ½ ρ V² S C_L(α)`. It grows with the
  **square of airspeed** `V` and with the **angle of attack `α`** (wing-to-airflow
  angle) — up to a point.
- **Weight `mg`** — down; in steady level flight **`L = mg`**.
- **Thrust `T`** — forward, from a propeller/jet; in steady cruise **`T = D`**.
- **Drag `D`** — opposing motion, `D = ½ ρ V² S C_D`.

```
            L (lift)
            ▲
            │
   D ◄──────●──────► T        steady level flight:  L = mg,  T = D
            │
            ▼
           mg (weight)
```

**The critical difference from a multirotor: the stall.** Lift rises with angle of
attack only until `α` reaches a **critical angle** (~15°); beyond it the airflow
**separates** from the wing, lift **collapses**, and the aircraft **stalls** and falls.
There is also a **minimum airspeed** below which the wing cannot make enough lift. So a
fixed-wing **must keep flying forward** — it cannot hover or slow below stall speed,
the fundamental constraint multirotors don't have. **Static stability** (a well-designed
plane naturally returns to level after a disturbance, thanks to tail surfaces and CG
placement) is a key advantage — unlike the inherently-unstable multirotor, a good
fixed-wing partly stabilizes *itself*. Control is via **aerodynamic surfaces**
(ailerons = roll, elevator = pitch, rudder = yaw) whose effectiveness **scales with
airspeed** (no airspeed → no control authority).

**GNC — Guidance, Navigation & Control** — the standard decomposition that organizes the
whole autonomy stack (and names what we've built):

```
   NAVIGATION ──► "Where am I?"      (state estimation: IMU/GPS fusion, EKF)
   GUIDANCE   ──► "Where should I go?" (trajectory generation, path planning)
   CONTROL    ──► "How do I get there?" (cascaded PID / the control loops)
        └── Navigation feeds Control the state; Guidance feeds it the reference ──┘
```

Every autonomous vehicle — drone, plane, rocket, spacecraft, self-driving car — runs
this loop: **estimate (N) → plan (G) → actuate (C)**, closed at high rate. This track
built all three for a quadrotor.

**The sim-to-real gap.** A controller that flies perfectly in simulation often fails on
hardware, because the real world adds what the model omitted:

- **Unmodeled dynamics** — motor lag, prop aerodynamics, airframe flex, the
  **ground effect** near surfaces, aerodynamic interactions between rotors.
- **Sensor reality** — noise, **bias drift**, vibration, latency, time
  synchronization, and limited sample rates (the very reasons we needed estimation).
- **Actuator limits** — saturation, deadbands, **battery sag** changing the thrust map
  mid-flight, ESC delays.
- **Disturbances** — wind, gusts, turbulence, payload changes.

**Crossing the gap:** higher-fidelity simulation and **domain randomization** (train/tune
across randomized parameters so the controller is **robust** to the unknown true
values), careful **system identification** (measure the real inertia, thrust constants,
delays), **robust/adaptive control** (margins and online adaptation), and **incremental
flight testing** (tethered → low/slow → full envelope). The discipline: **trust
simulation for design, but validate relentlessly on hardware** — the model is a map, not
the territory.

**The throughline of the whole track:** an aerial robot is **rigid-body dynamics**
(frames, attitude, EOM) made to fly by **feedback control** (cascaded PID stabilizing
an unstable, underactuated plant), pointed where you want by **trajectory generation**,
and told where it is by **state estimation** that fuses flawed but complementary sensors
— all wrapped in the **GNC** loop and hardened against the **sim-to-real** gap. From a
hovering quad to a long-range fixed-wing, it is the same physics and the same loop,
applied with ever more autonomy.
