
# Newton's second law: a first look

Kinematics describes motion; **kinetics** explains it. Newton's second law states that the net force equals mass times acceleration,
$$\sum \mathbf F = m\,\mathbf a,$$
a vector equation: it holds component by component. Mass is the measure of inertia — resistance to changes in velocity. Weight is a force, $W=mg$; on Earth $g\approx 9.81\,$m/s$^2$.

A free-body diagram (FBD) is the essential first step: isolate the body, draw every external force, choose axes, then write $\sum F_x=ma_x$ and $\sum F_y=ma_y$. For a block of mass $m$ on a frictionless incline of angle $\theta$, the only force along the slope is the weight component $mg\sin\theta$, so $a=g\sin\theta$ — independent of mass.

```mermaid
flowchart LR
  A[Isolate body] --> B[Draw all external forces - FBD]
  B --> C[Choose axes]
  C --> D[Sum F = m a per axis]
  D --> E[Solve for a or unknown force]
```

```plot
{"title": "Acceleration down a frictionless incline", "xLabel": "incline angle (deg)", "yLabel": "a (m/s^2)", "xRange": [0,90], "yRange": [0,10], "grid": true, "functions": [{"expr": "9.81*sin(x*0.01745)", "label": "a = g sin(theta)", "color": "#16a34a"}]}
```

**Next:** turn forces into quantitative kinetics in the Intermediate course.
