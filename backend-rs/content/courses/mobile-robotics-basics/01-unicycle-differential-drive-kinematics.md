# Unicycle & differential-drive kinematics

To control a robot we need **math that maps commands to motion**. For wheeled
ground robots the **unicycle model** is the elegant abstraction, and the
**differential-drive model** is the concrete machine that realizes it.

**The unicycle model.** Treat the robot as a point with a **heading θ**, commanded
by a **forward (linear) speed v** and a **turning (angular) rate ω**. Its pose
$(x, y, \theta)$ evolves as:

$$ \dot{x} = v\cos\theta, \qquad \dot{y} = v\sin\theta, \qquad \dot{\theta} = \omega $$

Read it directly: you always move **along your current heading** at speed v, while
your heading turns at rate ω. The non-holonomic constraint is built in — there is
**no sideways term** ($\dot{x}\sin\theta - \dot{y}\cos\theta = 0$). Almost every
planner and controller for ground robots is written in terms of (v, ω).

**The differential-drive model** is how a real two-wheel robot produces (v, ω).
Let the left/right wheels have radius $r$ and linear speeds $v_L$, $v_R$ (= $r$
times their angular speeds), separated by wheel base / track width $L$. Then:

$$ v = \frac{v_R + v_L}{2}, \qquad \omega = \frac{v_R - v_L}{L} $$

- Both wheels equal ($v_R = v_L$) → ω = 0 → **straight line**.
- Equal and opposite ($v_R = -v_L$) → v = 0 → **spin in place**.
- One wheel faster → curve, with **instantaneous radius** $R = \tfrac{L}{2}\cdot
  \tfrac{v_R + v_L}{v_R - v_L}$.

```
        v_R (right wheel)
   ┌──────●──────┐
   │      │      │   v = (v_R + v_L)/2     (how fast the body moves)
   │   <- L ->   │   ω = (v_R - v_L)/L     (how fast it turns)
   └──────●──────┘
        v_L (left wheel)         turns about a point on the wheel axis (the ICC)
```

**Forward kinematics** answers "given the wheel speeds, how does the pose move?" —
compute (v, ω), then integrate the unicycle equations. **Inverse kinematics**
answers "to achieve a desired (v, ω), what wheel speeds do I command?":

$$ v_R = v + \tfrac{\omega L}{2}, \qquad v_L = v - \tfrac{\omega L}{2} $$

That pair of formulas is what your motor controller runs every cycle: the planner
asks for (v, ω); inverse kinematics turns it into left/right wheel commands.

A subtlety: the equations assume **no wheel slip** and instantaneous speeds. Over
one small time step Δt we integrate them to update the pose — the basis of
**odometry**, next. If v and ω are constant over the step, the robot traces a
circular arc; for small Δt the simple Euler update $x \mathrel{+}= v\cos\theta\,
\Delta t$ (etc.) is accurate enough and is what most odometry code uses.

A constant (v, ω) traces a circle of **turning radius $R = v/\omega$**. Drag the
forward speed v and watch the radius scale — at fixed ω, going faster sweeps a wider
arc (and ω → 0 straightens it out, $R \to \infty$):

```plot
{"title": "Turning radius R = v/ω — drag the forward speed v", "xLabel": "turn rate ω (rad/s)", "yLabel": "turning radius R (m)", "xRange": [0.1, 2.0], "yRange": [0, 8], "controls": [{"name": "v", "label": "forward speed v (m/s)", "range": [1, 6], "step": 1, "value": 2}], "functions": [{"expr": "v / x", "label": "R = v/ω", "color": "#2563eb"}]}
```

Master these two models and you can command, simulate, and reason about any
diff-drive or unicycle robot. You'll integrate them into a trajectory next.
