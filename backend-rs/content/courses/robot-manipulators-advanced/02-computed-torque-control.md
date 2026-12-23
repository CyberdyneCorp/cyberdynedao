
# Computed-torque control

**Computed-torque control** (a.k.a. inverse-dynamics or feedback-linearizing
control) uses the dynamic model to *cancel* the nonlinear coupling, leaving a
clean linear error system. The control law:

$$\tau = M(q)\big(\ddot q_d + K_d\dot e + K_p e\big) + C(q,\dot q)\dot q + g(q)$$

with error $e = q_d - q$. Substituting into the equation of motion makes the
closed loop exactly $\ddot e + K_d\dot e + K_p e = 0$ — a decoupled second-order
system whose poles you place directly. Choosing $K_p=\omega_n^2$, $K_d=2\zeta\omega_n$
sets every joint's natural frequency and damping.

```python
import numpy as np

def computed_torque(M, C_qd, g, q, qd, q_des, qd_des, qdd_des, wn=20.0, zeta=1.0):
    Kp, Kd = wn**2, 2*zeta*wn
    e, ed = q_des - q, qd_des - qd
    a = qdd_des + Kd*ed + Kp*e            # commanded acceleration
    return M @ a + C_qd + g              # full inverse-dynamics torque

# M, C_qd (=C@qd), g come from RNEA / the dynamic model each cycle
```

With perfect model knowledge the joint error decays as a critically damped
second-order response — fast and overshoot-free:

```plot
{"title": "Tracking error under computed torque (critically damped)", "xLabel": "time (s)", "yLabel": "joint error (rad)", "xRange": [0,1], "yRange": [-0.1,0.6], "grid": true, "functions": [{"expr": "0.5*exp(-20*x)*(1 + 20*x)", "label": "e(t), wn=20, zeta=1", "color": "#16a34a"}]}
```

The catch is **model dependence**: errors in $M,C,g$ (payload changes, friction)
degrade the cancellation. Robust and adaptive variants add terms that estimate or
bound the model error online.

**Next:** operational-space and impedance control.
