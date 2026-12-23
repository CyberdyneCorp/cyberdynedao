
# Conservative forces and energy conservation

A force is **conservative** if the work it does is path-independent and derivable from a potential energy $V$: gravity ($V=mgy$) and ideal springs ($V=\tfrac12 kx^2$) qualify; friction and drag do not. When only conservative forces act, the total mechanical energy is constant:
$$T_1+V_1 = T_2+V_2.$$
This turns many problems into one algebraic line. For a pendulum released from rest at angle $\theta_0$, the speed at the bottom is $v=\sqrt{2gL(1-\cos\theta_0)}$ — no differential equation needed.

When non-conservative forces are present, account for them explicitly: $T_1+V_1+U_{nc}=T_2+V_2$, where $U_{nc}$ is (negative) work done by friction/drag.

```mermaid
flowchart LR
  A[Forces acting] --> B{Conservative only?}
  B -->|Yes| C[T1 + V1 = T2 + V2]
  B -->|No| D[Add U_nc work term]
  C --> E[Solve for v or h]
  D --> E
```

```plot
{"title": "Pendulum speed at bottom vs release angle (L=1 m)", "xLabel": "release angle (deg)", "yLabel": "v (m/s)", "xRange": [0,180], "yRange": [0,7], "grid": true, "functions": [{"expr": "sqrt(2*9.81*1*(1-cos(x*0.01745)))", "label": "v = sqrt(2gL(1-cos))", "color": "#dc2626"}]}
```

**Next:** force-over-time instead of force-over-distance.
