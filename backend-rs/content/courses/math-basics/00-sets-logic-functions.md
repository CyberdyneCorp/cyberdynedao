# Sets, logic & functions

Almost everything in math and programming is built from three ideas: **sets**
(collections), **logic** (true/false), and **functions** (mappings).

## Sets

A **set** is an unordered collection of distinct items: $A = \{1, 2, 3\}$.

| Operation | Math | In code (Python) |
|-----------|------|------------------|
| union | $A \cup B$ | `A | B` |
| intersection | $A \cap B$ | `A & B` |
| difference | $A \setminus B$ | `A - B` |
| membership | $x \in A$ | `x in A` |

Databases are set machines: a SQL `JOIN` is an intersection, `UNION` is a
union, `WHERE` filters a set.

## Logic

Propositions are **true (1)** or **false (0)**, combined with **AND** ($\wedge$),
**OR** ($\vee$), **NOT** ($\neg$) — exactly the `&&`, `||`, `!` of code and the
gates inside every CPU. A logical condition *is* a function returning 0 or 1:

```plot
{"title": "Logic as a function: the step (Heaviside)", "xLabel": "x", "yLabel": "x > 0 ?", "xRange": [-3, 3], "yRange": [-0.3, 1.3], "functions": [{"expr": "if(x > 0, 1, 0)", "label": "1 if x>0 else 0", "color": "#16a34a"}]}
```

That "1 if positive, else 0" is the indicator function — and softened, it's the
activation function of a neuron.

## Functions

A **function** $f$ maps each input to exactly one output, like a pure function
in code: same input → same output. Drag the input and watch the output it
produces on the curve $f(x) = x^2$:

```plot
{"title": "A function maps input → output", "xLabel": "input x", "yLabel": "output f(x)", "xRange": [-3, 3], "yRange": [0, 9], "controls": [{"name": "a", "range": [-3, 3], "value": 1.5, "label": "input x"}], "functions": [{"expr": "x^2", "label": "f(x) = x²", "color": "#2563eb"}], "points": [{"xExpr": "a", "yExpr": "a^2", "label": "(x, f(x))", "color": "#dc2626", "size": 7}]}
```

**Next:** the algebra of functions you'll use constantly.
