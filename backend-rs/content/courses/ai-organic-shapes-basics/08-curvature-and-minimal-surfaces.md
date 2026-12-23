
# Curvature and minimal surfaces

Organic shapes are **smooth and curved**, so we describe them with **curvature**.
At a point on a surface there are two **principal curvatures** $\kappa_1,
\kappa_2$. Two combinations matter: the **mean curvature** $H =
\tfrac{1}{2}(\kappa_1+\kappa_2)$ and the **Gaussian curvature** $K =
\kappa_1\kappa_2$. A sphere has $K>0$ (dome), a saddle has $K<0$ (like a Pringle),
a cylinder has $K=0$.

```mermaid
flowchart LR
  PT["Surface point"] --> K1["Principal kappa_1"]
  PT --> K2["Principal kappa_2"]
  K1 --> H["Mean H = (k1+k2)/2"]
  K2 --> H
  K1 --> G["Gaussian K = k1*k2"]
  K2 --> G
  H --> MIN["H = 0 -> minimal surface"]
```

A **minimal surface** has $H=0$ everywhere — it locally minimises area, like a
soap film on a wire loop. **Triply periodic minimal surfaces (TPMS)** such as the
**gyroid** tile space with $H\approx 0$, giving smooth, self-supporting,
double-curved walls that nature favours (butterfly-wing scales, beetle shells).
They have no sharp stress concentrations, which is mechanically excellent.

For a simple curved profile, curvature peaks where the shape bends hardest. For a
parabola $y=x^2$ the curvature is $\kappa = 2/(1+4x^2)^{3/2}$, largest at the
vertex:

```plot
{"title": "Curvature of a parabola y = x^2", "xLabel": "x", "yLabel": "curvature kappa", "xRange": [-2, 2], "yRange": [0, 2.2], "grid": true, "functions": [{"expr": "2/(1+4*x^2)^1.5", "label": "kappa peaks at the vertex", "color": "#2563eb"}]}
```

Curvature also bounds **stress concentration**: sharp corners (high $\kappa$)
concentrate stress, smooth fillets spread it — why organic forms rarely have sharp
internal angles.

**Next:** how computers represent organic shape.
