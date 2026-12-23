
# Nodes, elements and interpolation

Inside an element the unknown field is written as a weighted sum of the **nodal
values** $u_i$ using **shape functions** $N_i(x)$:

$$u(x) \approx \sum_{i=1}^{n} N_i(x)\,u_i.$$

The shape functions are the heart of FEM. Each $N_i$ equals $1$ at its own node
and $0$ at every other node (the **Kronecker-delta** property), and they sum to
$1$ everywhere (**partition of unity**), so a constant field is reproduced
exactly. For a 2-node linear bar element on $0 \le x \le L$:

$$N_1(x) = 1 - \frac{x}{L}, \qquad N_2(x) = \frac{x}{L}.$$

```plot
{"title": "Linear shape functions on a 2-node element (L = 1)", "xLabel": "position x", "yLabel": "N(x)", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - x", "label": "N1 = 1 - x/L", "color": "#2563eb"}, {"expr": "x", "label": "N2 = x/L", "color": "#16a34a"}]}
```

Because $u(x)$ is linear inside this element, its derivative (strain) is
**constant** — a real limitation that drives us to higher-order elements later.
A node shared by two elements forces the field to be **continuous** across the
boundary, which is exactly the inter-element compatibility we want.

```mermaid
flowchart LR
  N["Nodal values u_i"] --> SF["Shape functions N_i(x)"]
  SF --> F["Field u(x) = sum N_i u_i"]
  F --> D["Derivative -> strain / gradient"]
```

**Next:** the strong form and the weak (variational) form.
