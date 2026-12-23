
# Moment of a force & couples

A force not only pushes a body, it tends to **rotate** it about a point. The
**moment** (or torque) of a force about point $O$ is

$$M_O = F\,d,$$

where $d$ is the **perpendicular distance** (the moment arm) from $O$ to the
line of action of the force. In 2-D the moment is a scalar with a sign — counter-
clockwise positive by the usual convention. Equivalently, $M_O = \mathbf{r}
\times \mathbf{F}$, giving $M_O = x F_y - y F_x$ from the components of the
position vector $\mathbf{r}$ and the force.

For a fixed force, the moment grows linearly with the moment arm — moving a
wrench's grip out from the bolt multiplies the turning effect:

```plot
{"title": "Moment vs moment arm for a 50 N force", "xLabel": "moment arm d (m)", "yLabel": "moment M (N*m)", "xRange": [0, 0.6], "yRange": [0, 30], "grid": true, "functions": [{"expr": "50*x", "label": "M = 50 d", "color": "#2563eb"}]}
```

A **couple** is two equal, opposite, non-collinear forces. Their net force is
zero, but they produce a pure moment $M = F\,d$ that is the **same about every
point** — a free vector. Couples are how we model applied torques.

```mermaid
flowchart LR
  F1["F (up)"] -.->|"separation d"| F2["F (down)"]
  F1 --> C["Pure couple M = F d, same about any point"]
  F2 --> C
```

**Next:** isolating a body and drawing its free-body diagram.
