# Torque-speed characteristics & load matching

Every motor has a **torque-speed characteristic** $\tau_m(\omega)$, and every
load has its own demand curve $\tau_L(\omega)$. The drive settles at the
**operating point** where the two cross — that is where motor torque equals load
torque and the speed stops changing.

Common load curves:

- **Constant torque** (conveyors, hoists): $\tau_L$ flat with speed.
- **Fan / pump** (square law): $\tau_L \propto \omega^2$.
- **Constant power** (winders): $\tau_L \propto 1/\omega$.

Below, the blue curve is a motor whose torque falls with speed and the red curve
is a fan load rising as $\omega^2$; they cross at the steady operating point:

```plot
{"title": "Operating point = motor curve meets load curve", "xLabel": "speed ω (per-unit)", "yLabel": "torque τ (per-unit)", "xRange": [0, 1.2], "yRange": [0, 1.4], "functions": [{"expr": "1.2 - 0.9*x", "label": "motor τ(ω)", "color": "#2563eb"}, {"expr": "0.9*x^2", "label": "fan load ∝ ω²", "color": "#dc2626"}], "points": [{"x": 0.83, "y": 0.62, "label": "operating point", "color": "#16a34a", "size": 7}]}
```

**Load matching** means picking a motor (and gearing) whose curve crosses the
load at the desired speed with torque to spare for acceleration, and whose
continuous rating is not exceeded. Too small a motor stalls or overheats; too
large wastes cost and runs inefficiently.

The **acceleration** comes from the *gap* between the curves:
$J\,\dfrac{d\omega}{dt} = \tau_m - \tau_L$, where $J$ is the combined inertia.

**Next:** the power electronics that feed the motor.
