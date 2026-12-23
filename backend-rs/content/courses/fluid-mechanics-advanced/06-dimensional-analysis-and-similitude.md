
# Dimensional analysis and similitude

**Dimensional analysis** reduces a problem to dimensionless groups, slashing the
number of experiments. The **Buckingham Pi theorem** states that $n$ variables
in $k$ independent dimensions form $n-k$ independent dimensionless **Pi groups**.
Key groups in fluid mechanics:

- **Reynolds** $\mathrm{Re}=\rho VL/\mu$ — inertia/viscous
- **Mach** $\mathrm{Ma}=V/c$ — compressibility
- **Froude** $\mathrm{Fr}=V/\sqrt{gL}$ — free-surface/gravity
- **Weber** $\mathrm{We}=\rho V^2 L/\sigma$ — surface tension

**Similitude** lets a scale model predict full-scale behaviour when geometry is
similar and the governing Pi groups match. Matching $\mathrm{Re}$ for a 1:10 car
model needs 10x the velocity (or a pressurised/heavy-gas tunnel) — often the
core difficulty of model testing.

```plot
{"title": "Drag coefficient collapses onto Re (data collapse)", "xLabel": "log10(Re)", "yLabel": "C_D (sphere, schematic)", "xRange": [0, 6], "yRange": [0, 2], "grid": true, "functions": [{"expr": "24/exp(log(10)*x) + 0.4", "label": "Cd ~ 24/Re + 0.4", "color": "#16a34a"}]}
```

```python
import numpy as np

# Wind-tunnel matching: same Re for model and prototype
rho, mu = 1.2, 1.8e-5
Lp, Vp = 4.0, 30.0            # prototype length (m), speed (m/s)
Lm = 0.4                      # 1:10 model
Vm = Vp * (Lp/Lm)            # Re match (same fluid): V scales inversely with L
print(f"Model tunnel speed for Re match = {Vm:.0f} m/s")
```

**Next:** turbulence modelling and computational fluid dynamics.
