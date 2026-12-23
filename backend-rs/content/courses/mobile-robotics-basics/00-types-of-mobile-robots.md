# Types of mobile robots

A **mobile robot** moves through its environment, unlike a fixed factory arm. The
**drive geometry** — how the wheels (or legs) are arranged and actuated — decides
*how* it can move, and therefore shapes every controller and planner that follows.
A handful of archetypes cover almost everything you'll meet:

- **Differential drive** — two independently driven wheels on a common axle, plus
  passive caster(s) for balance. Drive both forward → go straight; spin them
  opposite → **rotate in place**. Cheap, simple, and the workhorse of indoor robots
  (Roomba, TurtleBot, warehouse AMRs). This is our reference platform.
- **Ackermann / car-like** — front wheels **steer**, rear wheels drive (like a car).
  It **cannot turn in place** — there is a minimum turning radius — which makes
  parking and tight maneuvers hard. The model for self-driving cars and any
  fast outdoor vehicle.
- **Omnidirectional** — special wheels (**mecanum** or **omni**) let the robot
  translate in **any** direction *and* rotate **independently** — it can slide
  sideways. Wonderful maneuverability (used in some warehouse and competition
  robots) at the cost of mechanical complexity and slip.
- **Tracked** — two continuous tracks (like a tank). Skid-steer kinematics, similar
  in spirit to differential drive but with heavy slip. Excellent on rough or soft
  terrain (search-and-rescue, agriculture, planetary rovers).
- **Legged** — 2, 4, or 6 legs. Can traverse stairs, rubble and gaps no wheel can,
  but the kinematics and balance control are far harder (Spot, humanoids).

```
 differential        Ackermann (car)       omni (mecanum)
   ◯───◯              ╱◯     ◯╲              ◯ ◯
   │   │   ← drive    (steer) (drive)        ↕ ↔   ← move any direction
   ◯───◯               ◯     ◯               ◯ ◯
 turn in place      min turn radius        translate + rotate freely
```

**Holonomic vs non-holonomic** is the deep distinction. A robot is **holonomic** if
its controllable degrees of freedom equal its total degrees of freedom in the plane
(x, y, θ) — an omni robot is holonomic: it can move instantly in any direction.
Differential-drive, Ackermann and tracked robots are **non-holonomic**: they
*cannot* move sideways. A diff-drive robot can eventually reach any (x, y, θ), but
only by combining forward motion and turning — never by sliding sideways. This
constraint is what makes parallel parking hard and what every path planner for
wheeled robots must respect.

The platform you pick fixes the **kinematic model** — the equations relating wheel
or steering commands to motion — and that model is the contract between your control
software and the physical robot. We start with the two simplest and most useful
models: the **unicycle** and the **differential drive**.
