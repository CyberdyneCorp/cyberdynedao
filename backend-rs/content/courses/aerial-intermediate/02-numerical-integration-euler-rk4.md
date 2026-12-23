# Numerical integration: Euler & RK4

The quadrotor equations of motion are nonlinear ODEs of the form `ẋ = f(x, u)` — no
closed-form solution. To **simulate** flight (and to run model-based estimators) we
**integrate numerically**: step the state forward in small time increments `dt`. The
choice of integrator trades **accuracy against cost**, and it matters.

**Explicit (forward) Euler** — the simplest method. Assume the derivative is constant
over the step:

$$ x_{k+1} = x_k + dt \cdot f(x_k, u_k) $$

One function evaluation per step, trivial to code. But it is only **first-order
accurate** (local error `∝ dt²`, global `∝ dt`), so it needs a **small `dt`** to be
accurate, and it tends to **inject energy** into oscillatory/rotational systems — a
simulated drone can slowly *gain* energy and drift unphysically if `dt` is too big.
Fine for a quick sketch or a very small step; risky for serious simulation.

**Runge–Kutta 4 (RK4)** — the workhorse. It samples the derivative at **four** points
within the step and takes a weighted average, canceling error terms:

$$ k_1 = f(x_k),\quad k_2 = f(x_k + \tfrac{dt}{2}k_1),\quad k_3 = f(x_k + \tfrac{dt}{2}k_2),\quad k_4 = f(x_k + dt\, k_3) $$
$$ x_{k+1} = x_k + \frac{dt}{6}\,(k_1 + 2k_2 + 2k_3 + k_4) $$

Four evaluations per step, but **fourth-order accurate** (global error `∝ dt⁴`) — so
for the *same* accuracy RK4 can take **far larger steps** than Euler, usually winning
overall despite the 4× per-step cost. It is the default for trajectory simulation,
physics, and flight dynamics.

```
 Euler:  ●────────►          1 sample, slope held flat -> drifts, needs tiny dt
            (one slope)

 RK4:    ●─·─·─·──►           4 samples averaged -> tracks curvature, big dt OK
          k1 k2 k3 k4
```

**Choosing `dt` and a method:**

- **Stability** — too large a `dt` makes *any* explicit method blow up; stiff or fast
  dynamics (high rotor/attitude bandwidth) force a smaller step.
- **Accuracy** — RK4 lets you relax `dt` for the same fidelity; Euler is acceptable
  only when `dt` is very small relative to the fastest dynamics.
- **Real-time** — onboard, the control loop *is* a fixed-step integrator (often
  semi-implicit Euler, which conserves energy better than plain Euler at the same
  cost), running at 400 Hz–1 kHz.

A subtle but important variant for physics: **semi-implicit (symplectic) Euler**
updates velocity first, then uses the **new** velocity to update position. It is the
same cost as plain Euler but does **not** artificially pump energy — which is why game
engines and many flight sims prefer it over naive forward Euler.

The practical rule: **forward Euler to understand, RK4 to simulate accurately,
semi-implicit Euler for cheap energy-stable real-time steps.** In the next lab you'll
integrate the quadrotor's vertical/hover dynamics with explicit Euler and watch the
state evolve step by step — and see how `dt` and thrust set the response.
