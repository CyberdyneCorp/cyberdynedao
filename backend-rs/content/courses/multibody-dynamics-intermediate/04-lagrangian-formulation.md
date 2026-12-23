
# Lagrangian formulation

The **Lagrangian** route trades vector force-balancing for scalar energy. Define $\mathcal L = T - V$ (kinetic minus potential energy) in terms of generalized coordinates. For unconstrained DOF,
$$\frac{d}{dt}\!\left(\frac{\partial \mathcal L}{\partial \dot q_k}\right) - \frac{\partial \mathcal L}{\partial q_k} = Q_k^{nc},$$
with $Q_k^{nc}$ the non-conservative generalized forces (motors, dampers). With constraints, add $\boldsymbol\Phi_{\mathbf q}^{\mathsf T}\boldsymbol\lambda$ exactly as before — the two formulations meet at the same descriptor equations.

The payoff is that reactions doing no work (ideal joints) never appear if you choose **minimal coordinates**. For a double pendulum with angles $\theta_1,\theta_2$, writing $T$ and $V$ and turning the crank yields the equations directly, with no joint forces to chase. The mass matrix $\mathbf M(\mathbf q)$ is now configuration-dependent and couples the coordinates.

```matlab
syms t1 t2 t1d t2d m1 m2 L1 L2 g real
% positions of the two bobs (planar double pendulum)
x1 =  L1*sin(t1);            y1 = -L1*cos(t1);
x2 = x1 + L2*sin(t2);        y2 = y1 - L2*cos(t2);
v1sq = (L1*t1d)^2;
v2sq = (L1*t1d)^2 + (L2*t2d)^2 + 2*L1*L2*t1d*t2d*cos(t1-t2);
T = 0.5*m1*v1sq + 0.5*m2*v2sq;          % kinetic energy
V = m1*g*y1 + m2*g*y2;                   % potential energy
Lag = T - V;                             % Lagrangian L = T - V
% EoM: d/dt(dL/dqdot) - dL/dq = 0  ->  use diff(...) symbolically
```

```plot
{"title": "Double-pendulum kinetic energy vs lead angle (schematic)", "xLabel": "theta1 (rad)", "yLabel": "T (J), unit params", "xRange": [-3,3], "yRange": [0,5], "grid": true, "functions": [{"expr": "0.5 + 2*sin(x)^2", "label": "T includes coupling cos(t1-t2)", "color": "#2563eb"}]}
```

**Next:** the differential-algebraic structure these equations share.
