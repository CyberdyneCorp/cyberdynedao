# Trajectory generation: waypoints & minimum snap

Knowing the state (estimation) and being able to track a reference (control) is not
enough — the autopilot also needs a **reference to track**: a smooth, dynamically
feasible **trajectory** through space and time. **Trajectory generation** turns a few
**waypoints** ("go here, then here") into a continuous `x(t)` the controller can
follow.

**Why not just fly straight lines between waypoints?** A piecewise-linear path has
**corners** — points of infinite curvature. Following one would demand an **instant**
change of velocity (infinite acceleration), which the rotors cannot produce; the drone
would overshoot the corner, slow to a stop, or shudder. We need a path that is **smooth
in its higher derivatives**, not just continuous in position.

**How smooth? The differential-flatness insight.** A quadrotor is **differentially
flat**: its entire state and all four inputs can be written as functions of the
**position** (`x, y, z`) and **yaw** (`ψ`) and their derivatives. This is a powerful
gift — it means we can **plan purely in position/yaw space** and recover the required
attitude and thrust algebraically, *provided the position trajectory is smooth enough*.
How smooth? Because **thrust** depends on acceleration and **body torque** (hence motor
commands) depends on the **snap** (the 4th derivative of position), a trajectory with
**continuous snap** maps to **smooth, feasible motor commands**.

**Minimum-snap trajectories.** The celebrated result (Mellinger & Kumar, 2011): generate
the trajectory that **minimizes the integral of snap squared** subject to passing
through the waypoints:

$$ \min \int_0^T \left\lVert \frac{d^4 \mathbf{r}(t)}{dt^4} \right\rVert^2 dt $$

The minimizer is a set of **piecewise polynomials** (typically degree 7+) joining the
waypoints, with continuity of position, velocity, acceleration, jerk, and snap enforced
at the junctions. Minimizing snap directly **minimizes the aggressiveness of the motor
commands**, giving trajectories that are both **smooth** and **aggressive yet
feasible** — exactly the fast, graceful flips and slaloms quadrotors are famous for.

```
 waypoints:      ●        ●          ●         ●
                  \      / \        /  ...
 straight lines:   \    /   \      /   → CORNERS = infinite curvature = infeasible
 min-snap poly:    ╭──────────────────╮  → smooth through velocity..SNAP,
                  ●                     ●    feasible & efficient motor commands
```

**The full pipeline** that produces a flyable trajectory:

```
 path planner (A*, RRT*) → waypoints → time allocation (how long per segment)
   → min-snap polynomial fit → reference x(t), and (via flatness) attitude + thrust
   → fed to the cascaded controller as the setpoint
```

**Practical pieces:** **time allocation** (how long to spend on each segment) strongly
affects feasibility and is often optimized jointly; **corridor / collision constraints**
keep the smooth path inside free space; and **replanning** handles dynamic obstacles. The
broader family (minimum-jerk, polynomial splines, and modern **MPC**, which optimizes the
trajectory online over a receding horizon) all share the goal: a **smooth, feasible,
optimal** reference.

The takeaway: trajectory generation bridges *discrete* planning (waypoints) and
*continuous* control (a reference `x(t)`), and **minimum-snap** is the canonical method
— it exploits the quad's differential flatness to make the smoothest path *also* the
most feasible one. With estimation, control, and now reference generation, only one
piece remains: assembling them into the full **GNC** stack and crossing the
**sim-to-real** gap.
