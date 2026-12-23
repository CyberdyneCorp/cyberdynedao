# Cascaded control: inner attitude, outer position

A multirotor is **underactuated** — 4 inputs (thrust + 3 torques) for 6 DOF — and, as
we saw, **you steer by tilting**: horizontal motion comes only from attitude. The
elegant architecture that exploits this is **cascaded (nested) control**: loops within
loops, each handling one layer of the dynamics at its own timescale.

**The cascade, from inside out:**

```
 position cmd ─►[ POSITION ]─►accel ─►[ ATTITUDE ]─►rate ─►[ RATE ]─►torque─►[ MIXER ]─► motors
   (slow,        (outer)         cmd    (mid)       cmd    (inner,            allocation
    ~50 Hz)                  desired tilt        desired ω   400-1000 Hz)
                                 │                              ▲
                                 └──────── attitude drives translation ───────┘
```

- **Inner loop — body-rate (and attitude) control.** The fastest loop (often
  400 Hz–1 kHz). It takes a desired attitude / angular rate and produces the **torques**
  to achieve it, by controlling the (open-loop-unstable) double-integrator attitude
  dynamics. This loop *keeps the drone flying* — it must be fast and robust.
- **Middle loop — attitude.** Converts a desired tilt into desired body rates fed to
  the rate loop. (Often the rate and attitude loops are described together as "the
  attitude controller.")
- **Outer loop — position / velocity.** The slowest loop. It takes a desired **position**
  and computes the **acceleration** needed to get there; since horizontal acceleration
  *is* tilt (`ẍ ≈ −g·θ` near hover), it outputs a **desired attitude** (and total
  thrust) for the inner loops to realize. "Go North" becomes "pitch nose-down a few
  degrees."

**Why nest the loops?** Three reasons that make cascade the universal multirotor
architecture:

- **It matches the physics.** The dynamics are naturally layered — torque sets
  attitude, attitude sets translation — so the controller mirrors that chain, each loop
  inverting one link.
- **Timescale separation.** The inner loop is **much faster** than the outer, so from
  the outer loop's view the inner loop is "instant" — you can design each loop almost
  **independently**, a huge simplification (design the fast attitude loop first, then
  the slow position loop assuming attitude is already achieved).
- **Robustness & saturation handling.** The fast inner loop rejects disturbances
  (gusts) before they corrupt position; limits (max tilt, max thrust) are naturally
  imposed between layers, and you can prioritize the inner (keep-it-flying) loop when
  actuators saturate.

**The rule of thumb:** each loop should be **~5–10× faster** than the loop outside it,
so timescale separation holds. Violate it (outer loop too fast, or inner too slow) and
the loops **fight each other** and oscillate.

This cascade is not unique to drones — it's the standard pattern for underactuated and
multi-rate systems (robot arms, cars, rockets). For a quadrotor it cleanly turns the
hard 6-DOF underactuated problem into a stack of simple **single-loop** problems, each
solvable with the **PID** controller of the next lesson — starting with the most
critical: stabilizing attitude.
