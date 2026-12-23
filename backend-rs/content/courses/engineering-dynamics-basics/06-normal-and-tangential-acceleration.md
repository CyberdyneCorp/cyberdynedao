
# Normal and tangential acceleration

On a curved path it is natural to resolve acceleration along the path (**tangential**) and across it (**normal**). The tangential part changes *speed*; the normal part changes *direction*:
$$a_t=\frac{dv}{dt},\qquad a_n=\frac{v^2}{\rho},$$
where $\rho$ is the radius of curvature and $v$ the speed. The normal component always points toward the center of curvature. Even at constant speed ($a_t=0$) a turning body accelerates, because $a_n\ne 0$ — this is why a car in a steady curve still needs lateral grip.

For a car of mass $m$ rounding a flat curve of radius $\rho$, the friction force must supply $m v^2/\rho$. At $v=20\,$m/s and $\rho=50\,$m the required centripetal acceleration is $8\,$m/s$^2$, near $0.8g$ — at the limit of dry-tire grip.

```mermaid
flowchart LR
  A[Total acceleration a] --> B[a_t = dv/dt : speeds up/slows down]
  A --> C[a_n = v^2/rho : changes direction]
  C --> D[points toward center of curvature]
```

```plot
{"title": "Normal acceleration vs speed (rho=50 m)", "xLabel": "v (m/s)", "yLabel": "a_n (m/s^2)", "xRange": [0,30], "yRange": [0,18], "grid": true, "functions": [{"expr": "x^2/50", "label": "a_n = v^2/rho", "color": "#2563eb"}]}
```

**Next:** motion seen from a moving frame.
