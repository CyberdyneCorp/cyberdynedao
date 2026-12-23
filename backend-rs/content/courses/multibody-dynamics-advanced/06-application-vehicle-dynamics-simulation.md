
# Application: vehicle dynamics simulation

A full vehicle model is a multibody system: sprung mass (chassis), four unsprung masses (wheels), suspension links, springs/dampers and tires. For handling studies engineers often start with the **bicycle model**, lumping each axle into one wheel. Its linear single-track equations in lateral velocity $v$ and yaw rate $r$ are
$$m(\dot v + Ur) = F_{yf}+F_{yr},\qquad I_z\dot r = a F_{yf} - b F_{yr},$$
with tire lateral forces $F_y = -C_\alpha\,\alpha$ from slip angle $\alpha$ and cornering stiffness $C_\alpha$. This predicts **understeer/oversteer** and the critical speed.

Full multibody vehicle models (Adams/Car, Simscape, CarMaker) add 3D suspension kinematics, anti-roll bars, compliant bushings and the nonlinear **Pacejka "Magic Formula"** tire, then run ride, handling and durability events.

```python
import numpy as np
from scipy.integrate import solve_ivp
m, Iz, a, b, Caf, Car, U = 1500., 2250., 1.2, 1.6, 80e3, 80e3, 25.
def bicycle(t, x, delta):
    v, r = x
    af = (v + a*r)/U - delta            # front slip angle
    ar = (v - b*r)/U                    # rear slip angle
    Fyf, Fyr = -Caf*af, -Car*ar
    return [(Fyf + Fyr)/m - U*r, (a*Fyf - b*Fyr)/Iz]
sol = solve_ivp(bicycle, [0, 4], [0, 0], args=(np.deg2rad(2),), max_step=0.01)
print(f"steady yaw rate {sol.y[1,-1]:.3f} rad/s")
```

```plot
{"title": "Yaw-rate step response to a steer input", "xLabel": "t (s)", "yLabel": "yaw rate (norm.)", "xRange": [0,4], "yRange": [0,1.2], "grid": true, "functions": [{"expr": "1 - exp(-2.5*x)", "label": "first-order rise", "color": "#16a34a"}]}
```

**Next:** make the simulator differentiable and optimize through it.
