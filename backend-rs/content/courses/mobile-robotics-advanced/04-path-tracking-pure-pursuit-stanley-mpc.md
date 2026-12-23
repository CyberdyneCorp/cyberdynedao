# Path tracking: pure pursuit, Stanley & MPC

The planner gives a **geometric path** (waypoints); the robot must actually **drive**
it, correcting for drift, disturbances and its own kinematics. **Path tracking**
(a.k.a. trajectory following) is the **controller** that turns a path into wheel/steer
commands — the last link from plan to motion.

The job: minimize the **cross-track error** (lateral distance from the path) and the
**heading error** (misalignment with the path direction), smoothly, while respecting
the robot's non-holonomic limits.

**Pure pursuit** — the simplest and most popular tracker. Pick a point on the path a
**lookahead distance $L_d$** ahead of the robot, and command a **steering / turn**
that drives the robot along the **circular arc** to that point. For a car-like robot
the steering angle is

$$ \delta = \arctan\!\left(\frac{2 \ell \sin\alpha}{L_d}\right) $$

(ℓ = wheelbase, α = angle to the lookahead point); for a unicycle/diff-drive you
command a curvature $\kappa = \tfrac{2\sin\alpha}{L_d}$, i.e. $\omega = \kappa v$. The
**lookahead $L_d$ is the key knob**:

- **Short $L_d$** → tight, aggressive tracking, but **oscillation** / instability.
- **Long $L_d$** → smooth and stable, but **cuts corners** (large tracking error).

Often $L_d$ scales with speed (look farther when going faster). It's geometric,
intuitive, and robust — the default for many robots and the lab next.

```
   pure pursuit:                path ····●···· lookahead point (L_d ahead)
                                    ╱α            steer along the arc to it
        robot ──►(arc)────────────●
                 chosen turn brings the robot onto the path
```

**Stanley controller** (of DARPA Grand Challenge fame) — steers using **both** the
heading error **and** a term proportional to the cross-track error
($\delta = \theta_e + \arctan(k\, e / v)$). It corrects cross-track error more
directly than pure pursuit and has nice stability properties; a strong choice for
car-like vehicles.

**Model Predictive Control (MPC)** — the heavyweight, optimal approach. At each step
it uses the robot's **dynamics model** to **predict** the trajectory over a short
**horizon** for candidate command sequences, **optimizes** the commands to minimize a
cost (tracking error + control effort) **subject to constraints** (speed, steering,
acceleration, obstacle limits), executes the **first** command, then **re-plans** next
step (**receding horizon**). MPC handles constraints and dynamics **explicitly** and
gives the smoothest, most capable tracking — at a real **computational cost**, which
is why it's now common in self-driving cars and high-performance robots.

```
  pure pursuit   geometric, 1 knob (L_d)     simple, robust; tunes by feel
  Stanley        heading + cross-track term  direct error correction (cars)
  MPC            predict + optimize horizon  optimal, handles constraints; costly
```

**The trade-off:** **simplicity vs capability.** Pure pursuit/Stanley are cheap,
robust, and everywhere; MPC is powerful and constraint-aware but heavy. All three
close the loop from **path → command**, completing the autonomy stack: **SLAM** (map
+ localize) → **planning** (find a path) → **avoidance** (stay safe) → **tracking**
(drive it). That full pipeline — perception, estimation, planning, control, woven
together — is what makes a robot **autonomous**. You'll implement pure-pursuit
steering next.
