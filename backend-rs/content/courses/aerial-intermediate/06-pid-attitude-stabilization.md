# PID attitude stabilization

The inner attitude loop must hold a (open-loop-unstable) double-integrator axis at a
commanded angle, fast and without oscillation. The tool that does this on virtually
every drone is the **PID controller** — proportional, integral, derivative feedback —
simple, tunable, and remarkably effective on the linearized hover model.

**The PID law.** Given the error `e = φ_desired − φ` (commanded minus measured angle),
the control torque is

$$ \tau = K_p\, e + K_i \int e\, dt + K_d\, \frac{de}{dt} $$

Each term has a clear job on the double-integrator attitude plant:

- **P (proportional), `K_p e`** — a restoring torque proportional to error. It supplies
  the **missing "spring"** the double integrator lacks, pulling the angle back toward
  the target. Higher `K_p` → stiffer, faster — but P alone on a double integrator
  **oscillates** (it's an undamped spring).
- **D (derivative), `K_d ė`** — torque opposing the *rate* of error change: **damping**.
  It supplies the missing "friction," killing the oscillation P creates. P+D turns the
  axis into a well-behaved damped second-order system — the **core** of attitude
  control. (Conveniently, `ė ≈ −φ̇ = −p`, the gyro rate — so D is essentially **rate
  feedback**, which is why the inner loop is often literally a *rate* controller.)
- **I (integral), `K_i ∫e`** — accumulates persistent error to cancel **steady-state
  bias** (a slightly off CG, a constant wind, motor mismatch) that P+D would otherwise
  leave as a small standing offset. Powerful but prone to **integral windup**
  (the integrator over-charges during saturation) — real controllers add **anti-windup**.

```
   e ─┬─► Kp·e ───────────┐
      ├─► Ki·∫e dt ────────┼──(+)──► τ ──► [ 1/(J s²) ] ──► φ  (double integrator)
      └─► Kd·de/dt ───────┘                        │
                ▲──────────────── measured φ ──────┘   (feedback)
   P = stiffness (spring) | D = damping (friction) | I = removes steady bias
```

**Tuning the response — the P/D balance is everything** on attitude:

```
 too little D (under-damped):  fast but OVERSHOOTS and rings — wobbly, can go unstable
 too much   D (over-damped):   smooth but SLUGGISH, slow to reach the target
 right P/D:                    crisp rise, little overshoot, quick settle (critically-ish damped)
 add I:                        removes any residual offset (trim, wind) — but watch windup
```

Drag the damping slider on a model second-order step response to feel it:

```plot
{"title": "Attitude step response — drag damping (P fixed): more D ⇒ less overshoot", "xLabel": "time (s)", "yLabel": "roll angle (normalised)", "xRange": [0, 6], "yRange": [0, 1.8], "controls": [{"name": "z", "label": "damping ratio ζ", "range": [0.1, 1.5], "step": 0.05, "value": 0.3}], "functions": [{"expr": "1 - exp(-z*3*x) * cos(3*x*sqrt(abs(1-z*z)))", "label": "step response (ζ sets overshoot)", "color": "#2563eb"}]}
```

(Low ζ rings and overshoots; ζ ≈ 0.7 is the classic crisp-with-little-overshoot
sweet spot; ζ ≥ 1 is over-damped and sluggish — exactly the P/D trade-off above.)

**Practical notes for real drones:** the **D term amplifies noise** (differentiating a
gyro signal), so it's filtered and/or replaced by direct rate feedback; **gains scale
with inertia** (a bigger drone needs bigger `K_p`); and the same PID structure repeats
for **all three axes** (roll, pitch, yaw) and the altitude/position loops, with
different gains.

The big picture: PID on the **decoupled double-integrator** attitude model gives a
fast, stable inner loop — P for stiffness, D for damping, I for bias — and nesting it
inside the cascade stabilizes the whole vehicle. You'll implement a PID roll
stabilizer next and watch a disturbed roll angle converge to the commanded attitude.
