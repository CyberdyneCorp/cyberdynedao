# The chain rule & computational graphs

Every model is a **composition** of simple steps. To differentiate it you only
need one rule applied repeatedly: the **chain rule**.

$$\frac{d}{dx}\,f\big(g(x)\big) = f'\big(g(x)\big)\cdot g'(x).$$

"Multiply the local slopes along the path." For $h(x) = \sin(x^2)$ the path is
$x \to x^2 \to \sin(\cdot)$, so $h'(x) = \cos(x^2)\cdot 2x$. Drag the point and
check the tangent matches that product:

```plot
{"title": "Chain rule: slope of a composite h(x) = sin(x²)", "xLabel": "x", "yLabel": "h(x)", "xRange": [-2.5, 2.5], "yRange": [-1.6, 1.6], "controls": [{"name": "a", "range": [-2.4, 2.4], "value": 1, "label": "point a"}], "functions": [{"expr": "sin(x^2)", "label": "h(x) = sin(x²)", "color": "#2563eb"}], "parametric": [{"x": "a + u", "y": "sin(a^2) + cos(a^2)*2*a*u", "param": "u", "range": [-1, 1], "color": "#dc2626", "label": "tangent, slope cos(a²)·2a"}], "points": [{"xExpr": "a", "yExpr": "sin(a^2)", "color": "#dc2626", "size": 7}]}
```

## Computational graphs

We draw a calculation as a **graph**: inputs and parameters flow forward through
operations to an output (a loss). This is literally how PyTorch, TensorFlow and
JAX represent a model.

```mermaid
flowchart LR
  x((x)) --> M1["× w"]
  w((w)) --> M1
  M1 --> A1["+ b"]
  b((b)) --> A1
  A1 --> R["ReLU"]
  R --> L["loss (y − ŷ)²"]
  y((y)) --> L
```

Each node has a simple **local derivative** with respect to its inputs. The
**multivariable chain rule** combines them: if a quantity feeds several paths,
you *add* the contributions from each path.

$$\frac{\partial L}{\partial x} = \sum_{\text{paths}} \;\prod_{\text{edges on path}} (\text{local derivative}).$$

**Next:** doing this efficiently, backwards — backpropagation.
