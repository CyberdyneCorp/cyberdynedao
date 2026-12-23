
# Inertia matching and reflected load

Through a reducer of ratio $N$, the load inertia *seen by the motor* is divided
by $N^2$: $J_\text{refl} = J_\text{load}/N^2$. The **inertia ratio**
$J_\text{load,refl} / J_\text{motor}$ governs how well the motor can control the
load. A common rule of thumb keeps it below 5–10:1 for responsive servos;
higher ratios make the system sluggish and prone to resonance.

For a load on a screw of lead $L$, mass $m$ reflects to the motor as a rotary
inertia $J = m\,(L/2\pi)^2$, which is why fine-lead screws make heavy loads
"feel" small to the motor.

```mermaid
flowchart LR
    JM[Motor inertia Jm] --> SUM[Total inertia at motor]
    JG[Gearbox inertia] --> SUM
    JL[Load inertia / N^2] --> SUM
    SUM --> ACC[Acceleration = torque / J_total]
```

There is an optimum: the gear ratio that **minimizes** the motor torque needed
to accelerate a given load is $N^\star = \sqrt{J_\text{load}/J_\text{motor}}$,
which exactly *matches* reflected load inertia to motor inertia. Near this point
the acceleration torque is least.

```plot
{"title": "Acceleration torque vs gear ratio (normalized)", "xLabel": "gear ratio N", "yLabel": "required torque (norm)", "xRange": [1,12], "yRange": [0,4], "grid": true, "functions": [{"expr": "x/10 + 4/x", "label": "torque(N) with optimum near matched inertia", "color": "#2563eb"}]}
```

The curve is U-shaped: too little reduction overworks the motor against the load,
too much wastes torque accelerating the reducer and motor rotor themselves.

**Next:** RMS-torque thermal sizing.
