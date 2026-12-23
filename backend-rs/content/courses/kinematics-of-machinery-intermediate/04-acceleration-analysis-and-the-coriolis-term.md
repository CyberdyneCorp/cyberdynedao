
# Acceleration analysis and the Coriolis term

Differentiating the velocity loop again gives the **acceleration equations**.
For a point fixed on a rotating link, total acceleration has a **normal**
(centripetal) part $\omega^2 r$ directed inward and a **tangential** part
$\alpha r$ perpendicular to the link:

$$\mathbf{a} = \underbrace{-\omega^2 \mathbf{r}}_{\text{normal}} + \underbrace{\boldsymbol{\alpha}\times\mathbf{r}}_{\text{tangential}}$$

When a point also **slides along** a rotating link (slider in a rotating slot,
Scotch yoke, Geneva mechanism), an extra **Coriolis acceleration** appears:

$$\mathbf{a}_{cor} = 2\,\boldsymbol{\omega}\times\mathbf{v}_{rel}, \qquad |\mathbf{a}_{cor}| = 2\,\omega\, v_{rel}$$

Forgetting this term is the classic beginner error. The four-bar acceleration
loop is again linear in $\alpha_3,\alpha_4$ once positions and velocities are
known:

```matlab
% Four-bar angular accelerations (positions/velocities already solved)
A = [-r3*sin(th3),  r4*sin(th4);
      r3*cos(th3), -r4*cos(th4)];
b = [ r2*a2*sin(th2) + r2*w2^2*cos(th2) + r3*w3^2*cos(th3) - r4*w4^2*cos(th4);
     -r2*a2*cos(th2) + r2*w2^2*sin(th2) + r3*w3^2*sin(th3) - r4*w4^2*sin(th4)];
alpha = A\b;          % [alpha3; alpha4]
```

The coupler-point acceleration magnitude over a cycle reveals where inertia loads
peak:

```plot
{"title": "Coupler-point acceleration over a cycle", "xLabel": "crank angle (rad)", "yLabel": "acceleration (m/s^2)", "xRange": [0, 6.28], "yRange": [0, 12], "grid": true, "functions": [{"expr": "6+5*cos(2*x)", "label": "|a| coupler point", "color": "#dc2626"}]}
```

**Next:** designing cam profiles for prescribed follower motion.
