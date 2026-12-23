# The full quadrotor equations of motion

Now we assemble the complete **equations of motion (EOM)** of a quadrotor — the set of
coupled ODEs that, given the four motor commands, predict every aspect of the flight.
This model is the heart of any simulator, and the plant every controller is designed
against.

**The state** (12 numbers, the classic 6-DOF set):

- position `p = (x, y, z)` (inertial),
- velocity `v = (ẋ, ẏ, ż)` (inertial) — or body `v_b`,
- attitude `(φ, θ, ψ)` (or quaternion `q`),
- body angular rate `ω = (p, q, r)`.

**The inputs** (from motor mixing): total thrust `T` and the three torques
`τ = (τ_φ, τ_θ, τ_ψ)`.

**Translational dynamics** — Newton's law with gravity plus rotated thrust (thrust acts
along body −z, i.e. the third column of `R` gives the world thrust direction):

$$ \ddot{x} = -\tfrac{T}{m}(c\phi\, s\theta\, c\psi + s\phi\, s\psi) $$
$$ \ddot{y} = -\tfrac{T}{m}(c\phi\, s\theta\, s\psi - s\phi\, c\psi) $$
$$ \ddot{z} = g - \tfrac{T}{m}\, c\phi\, c\theta $$

(in NED, `g` positive down; the trig is exactly `R`'s third column, which is where the
thrust points). When level (`φ = θ = 0`) the first two vanish and `z̈ = g − T/m` — pure
vertical motion, hover at `T = mg`.

**Rotational dynamics** — Euler's equation for a diagonal inertia `J`, written out per
axis (the cross-coupling terms come from `ω × Jω`):

$$ \dot{p} = \frac{\tau_\phi + (J_{yy} - J_{zz})\, q\, r}{J_{xx}} $$
$$ \dot{q} = \frac{\tau_\theta + (J_{zz} - J_{xx})\, p\, r}{J_{yy}} $$
$$ \dot{r} = \frac{\tau_\psi + (J_{xx} - J_{yy})\, p\, q}{J_{zz}} $$

The bracketed products are the gyroscopic coupling; near hover (small rates) they're
tiny, which is why a **linearized hover model** decouples the axes so nicely.

**Attitude kinematics** — body rates to Euler-angle rates (the `1/cos θ` map from the
basics), or `q̇ = ½ q⊗ω` for the quaternion.

```
  motors → mixing → (T, τ)
            │
            ├─ translational:  p̈ = g ẑ − (T/m)·(thrust direction from R)
            └─ rotational:     J ω̇ = τ − ω×Jω ,   then attitude kinematics
            ↓
         full 12-state evolution (a simulator)
```

**The structure to internalize — underactuation and cascade.** Notice `T` and `τ`
appear in **different** equations: torques set the **attitude**, and the attitude
*direction* of `T` then sets the **horizontal** acceleration. You cannot command `ẍ`
directly — you command it *through* attitude. This is the mathematical root of the
**cascaded control** architecture (an attitude inner loop inside a position outer loop)
that we build later in this course.

These EOM are **nonlinear and coupled**, so we rarely solve them on paper — we
**integrate them numerically** to simulate flight. How to do that accurately (Euler vs
RK4) is the next lesson, and then you'll integrate this very model in a lab.
