# Stokes' theorem & Maxwell

**Stokes' theorem** is Green's theorem lifted into 3D: the circulation of $\vec F$ around the boundary curve of a surface equals the flux of its curl through that surface:

$$\oint_{\partial S} \vec F \cdot d\vec r = \iint_S (\nabla \times \vec F) \cdot \hat n\, dA.$$

All three theorems are one idea — *what happens on the boundary is the sum of what happens inside*:

```mermaid
flowchart TB
  G["Green (2D circulation)"] --> S["Stokes (3D circulation = flux of curl)"]
  D["Divergence / Gauss (flux = enclosed divergence)"]
  S --> M["Maxwell equations"]
  D --> M
```

Their payoff is **electromagnetism**: Gauss's law (divergence theorem), Faraday's law and Ampère's law (Stokes' theorem) are Maxwell's four equations — the same equations that predict light. Vector calculus is literally the language Maxwell wrote physics in.

**Next:** verify a theorem in code.