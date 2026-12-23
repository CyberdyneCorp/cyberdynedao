# A design case study

Let's design a stabilising controller for the classic **inverted pendulum on a
cart** — a nonlinear, unstable, under-actuated benchmark — using the whole track
end to end. Goal: keep the pole upright while parking the cart, despite sensor
noise and a shove.

**1. Model & states.** States $\mathbf{x} = [\,p,\ \dot p,\ \theta,\
\dot\theta\,]^\top$ (cart position/velocity, pole angle/rate), input $u$ =
motor force. The dynamics $\mathbf{f}(\mathbf{x}, u)$ are nonlinear (they contain
$\sin\theta$, $\cos\theta$).

**2. Linearize.** About the upright equilibrium ($\theta = 0$), take the Jacobian
to get $(A, B)$. An eigenvalue of $A$ sits in the **right half-plane** — confirming
open-loop instability.

**3. Check structure.** Form $\mathcal{C} = [B\ AB\ A^2B\ A^3B]$: full rank,
so **controllable** — we can place the poles. Form $\mathcal{O}$ from the measured
outputs (cart position + pole angle): full rank, so **observable** — we can
estimate the velocities we don't measure.

**4. Design feedback.** Choose **LQR** with $Q$ weighting pole angle heavily
(keep it upright) and cart position lightly, and $R$ moderate (limited motor).
Solve the Riccati equation for $K$.

**5. Design the estimator.** Build a **Kalman filter** for the noisy
position/angle sensors to reconstruct $[\dot p,\ \dot\theta]$ and reject noise.

**6. Combine (separation principle).** The compensator is LQR-on-the-estimate —
an **LQG** controller. Closed-loop poles = LQR poles ∪ filter poles, all in the
left half-plane.

```mermaid
flowchart LR
  R["reference (upright, cart=0)"] --> SUM(("+"))
  SUM -- "force u" --> CP["cart-pendulum plant (nonlinear)"]
  CP -- "noisy p, θ" --> KF["Kalman filter -> x-hat"]
  KF -- "x-hat (p, ṗ, θ, θ̇)" --> K["-K (LQR)"]
  K --> SUM
  D["disturbance / shove"] -.-> CP
```

**7. Verify.** Simulate against the **nonlinear** model: the controlled state
returns to upright after a shove, while the uncontrolled pole falls away. The
controlled angle decays; the uncontrolled one diverges:

```plot
{"title": "Case study: controlled pole recovers, uncontrolled diverges", "xLabel": "time t", "yLabel": "pole angle θ (rad)", "xRange": [0, 8], "yRange": [-0.5, 1.6], "functions": [{"expr": "0.2*exp(0.6*x)", "label": "uncontrolled (falls over)", "color": "#dc2626"}, {"expr": "0.2*exp(-0.9*x)*cos(1.6*x)", "label": "LQG-controlled (recovers)", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "upright target θ = 0", "color": "#16a34a", "size": 5}]}
```

**Beyond.** If the pole carries an unknown load, add **adaptation**; if there are
hard force/track limits, swap the LQR for **MPC**; if the parameters are uncertain,
harden with **H-infinity**. Every tool in this track plugs into the same
state-space frame.

**Next:** check what you've learned.
