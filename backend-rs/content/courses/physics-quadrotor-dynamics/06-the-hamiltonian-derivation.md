# The Hamiltonian derivation

The **Hamiltonian** reformulates the same physics in terms of **momenta**
instead of velocities — turning $n$ second-order equations into $2n$
first-order ones, which is exactly the state-space form a simulator or
controller wants.

## From Lagrangian to Hamiltonian

1. Define the **generalised momentum** conjugate to each coordinate:

$$p_i = \frac{\partial \mathcal{L}}{\partial \dot q_i}.$$

For translation this is ordinary momentum $p_x = m\dot x$; for rotation it's
angular momentum.

2. **Legendre transform** to get the Hamiltonian (for our system, the total
energy):

$$\mathcal{H}(\mathbf{q}, \mathbf{p}) = \sum_i p_i \dot q_i - \mathcal{L} = T_{\text{kin}} + V.$$

3. The dynamics are **Hamilton's equations**:

$$\dot q_i = \frac{\partial \mathcal{H}}{\partial p_i}, \qquad
\dot p_i = -\frac{\partial \mathcal{H}}{\partial q_i} + Q_i.$$

## For the quadrotor's vertical axis (illustration)

With $\mathcal{H} = \dfrac{p_z^2}{2m} - mgz$ and thrust as the applied force:

$$\dot z = \frac{\partial \mathcal{H}}{\partial p_z} = \frac{p_z}{m}, \qquad
\dot p_z = -\frac{\partial \mathcal{H}}{\partial z} + F_z = mg - T.$$

Together: $m\ddot z = mg - T$ — **identical** to Newton and Lagrange.

## The phase-space picture

The Hamiltonian's natural view is **phase space** — position against momentum. A
conservative system holds $\mathcal{H}$ constant, so its state endlessly circles
a **closed orbit** (add damping and the orbit spirals inward). Press **Play** to
watch the state $(q, p)$ ride one constant-energy loop:

```plot
{"title": "Phase space: motion as a closed orbit", "xLabel": "position q", "yLabel": "momentum p", "xRange": [-2.3, 2.3], "yRange": [-2.3, 2.3], "equal": true, "animate": {"param": "t", "range": [0, 6.283], "label": "time"}, "parametric": [{"x": "2*cos(s)", "y": "2*sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "constant-energy orbit"}, {"x": "1.1*cos(s)", "y": "1.1*sin(s)", "param": "s", "range": [0, 6.283], "color": "#e2e8f0", "label": "lower energy"}], "points": [{"xExpr": "2*cos(t)", "yExpr": "-2*sin(t)", "label": "state (q,p)", "color": "#2563eb", "size": 7, "trail": true}]}
```

LC circuits, pendulums and mass–springs all trace these loops — with energy
methods you read the motion straight off the geometry.

## Why three methods?

| Method | Works with | Best when |
|--------|-----------|-----------|
| **Newton–Euler** | forces & torques | building physical intuition, sensors in body frame |
| **Lagrangian** | energies $T-V$ | complex/constrained systems; constraint terms auto-appear |
| **Hamiltonian** | energies & momenta | state-space form, controls, energy methods, numerics |

All three describe the **same quadrotor** and yield the **same equations of
motion** — they're different languages for one truth.

**Next:** integrate the equations in code.
