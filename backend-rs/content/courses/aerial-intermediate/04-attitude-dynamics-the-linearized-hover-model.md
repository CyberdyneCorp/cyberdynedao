# Attitude dynamics & the linearized hover model

Stabilizing a multirotor is overwhelmingly about **attitude** — keeping it upright. So
we zoom in on the **rotational** equations and, crucially, **linearize** them around
hover, because the simple linear model that results is what makes controller design
tractable.

**The full attitude dynamics** (from Euler's equation, diagonal inertia):

$$ J_{xx}\dot{p} = \tau_\phi + (J_{yy}-J_{zz})\,q r, \quad J_{yy}\dot{q} = \tau_\theta + (J_{zz}-J_{xx})\,p r, \quad J_{zz}\dot{r} = \tau_\psi + (J_{xx}-J_{yy})\,p q $$

plus the kinematics linking body rates `(p, q, r)` to Euler-rate `(φ̇, θ̇, ψ̇)`.

**Linearizing around hover.** At hover the vehicle is level (`φ ≈ θ ≈ 0`) with small
angular rates. Under those assumptions two big simplifications happen:

- The **gyroscopic products** `qr, pr, pq` are products of *small* quantities → ≈ 0, so
  the **three axes decouple**.
- The body-rate→Euler-rate map becomes the **identity** (`cos θ ≈ 1`, `sin φ ≈ 0`), so
  `φ̇ ≈ p`, `θ̇ ≈ q`, `ψ̇ ≈ r`.

The attitude per axis collapses to a beautifully simple **double integrator**. For
roll:

$$ \ddot{\phi} \approx \frac{\tau_\phi}{J_{xx}} $$

That is: **torque in → angular acceleration → (integrate) rate → (integrate) angle.**
Each axis is an independent "torque drives angle through two integrators," exactly like
a mass on a frictionless track but rotational.

```
   τ_φ ──[ 1/J_xx ]──► φ̈ ──[ ∫ ]──► φ̇ (=p) ──[ ∫ ]──► φ
        torque        ang. accel    roll rate         roll angle
   (a DOUBLE INTEGRATOR per axis — and it is OPEN-LOOP UNSTABLE)
```

**Why this matters:** a double integrator is **marginally/open-loop unstable** — with
no control, any disturbance makes the angle drift away and never returns (two poles at
the origin). There is **no natural restoring force** keeping a quad level (unlike a
pendulum or a plane's static stability). Therefore the attitude **must be actively
stabilized by feedback** — which is precisely why every multirotor runs a fast inner
attitude loop, and why we reach for **PID** next.

**The payoff of linearization:** three **decoupled double integrators** are the
friendliest possible plant. Classic linear control (PID, pole placement, LQR) applies
directly, gains are easy to reason about, and a controller tuned on this model works
beautifully near hover (where drones spend most of their time). Far from hover —
aggressive flips, high-rate maneuvers — the coupling returns and you need the full
nonlinear model or gain scheduling, but the linear hover model is the foundation.

So attitude stabilization reduces to: **close a feedback loop around a double
integrator, per axis.** The tool that does it — proportional, integral, derivative
action — and how it stabilizes and shapes the response is the next lesson, with a roll
stabilization lab to follow.
