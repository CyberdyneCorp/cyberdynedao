# Multiple integrals, surfaces & flux

A **double integral** $\iint_R f\,dA$ adds a scalar field over a 2D region (volume under a surface, total mass, total charge); a **triple integral** does the same over a 3D solid.

**Flux** measures how much of a vector field passes *through* a surface — the flow rate across it:

$$\Phi = \iint_S \vec F \cdot \hat n\, dA,$$

where $\hat n$ is the surface's unit normal. Only the component of $\vec F$ *through* the surface counts. Think of water through a net, heat through a wall, or electric field through a closed shell. Here is a surface over a region — the volume beneath it is a double integral:

```plot
{"mode": "3d", "title": "Volume under a surface = ∬ f dA", "xRange": [-2, 2], "yRange": [-2, 2], "zRange": [0, 4], "azimuth": 40, "elevation": 30, "zLabel": "f", "surfaces": [{"expr": "1 + cos(x)*cos(y)", "color": "#2563eb"}]}
```

The next three theorems each say: an integral over a region equals an integral over its **boundary**.

**Next:** Green's theorem.