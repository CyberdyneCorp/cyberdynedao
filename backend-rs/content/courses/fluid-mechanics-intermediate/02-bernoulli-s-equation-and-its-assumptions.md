
# Bernoulli's equation and its assumptions

Integrating the inviscid momentum equation (Euler) along a streamline for
**steady, incompressible, frictionless** flow gives **Bernoulli's equation**:

$$p + \tfrac{1}{2}\rho V^2 + \rho g z = \text{const}.$$

Each term is a pressure: **static** $p$, **dynamic** $\tfrac12\rho V^2$, and
**hydrostatic** $\rho g z$. Dividing by $\rho g$ gives the **head** form
(pressure head + velocity head + elevation head = total head).

The assumptions matter: no viscosity, along one streamline, steady,
incompressible, no shaft work. Where they hold, faster flow means lower static
pressure — the basis of the **Venturi** and the **Pitot tube**, which reads
stagnation pressure to give speed $V=\sqrt{2(p_0-p)/\rho}$.

```plot
{"title": "Static pressure drop with speed (Bernoulli, p0 = 100 kPa)", "xLabel": "speed V (m/s)", "yLabel": "static pressure p (kPa)", "xRange": [0, 30], "yRange": [0, 110], "grid": true, "functions": [{"expr": "100 - 0.5*1.2*x^2/1000", "label": "p = p0 - rho V^2 / 2", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  IN["Inlet: high p, low V"] --> TH["Throat: low p, high V"]
  TH --> OUT["Outlet: recovers p"]
  TH --> M["Measure dp -> infer Q"]
```

```python
rho = 1000.0
dp = 8000.0                    # Pa, p0 - p from a Pitot tube
V = (2*dp/rho)**0.5           # Bernoulli speed
print(f"V = {V:.2f} m/s")
```

**Next:** the momentum equation and the forces flows exert.
