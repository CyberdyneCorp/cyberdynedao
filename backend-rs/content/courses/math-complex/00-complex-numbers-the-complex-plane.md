# Complex numbers & the complex plane

A **complex number** $z = a + bi$ (with $i^2 = -1$) is a **point in the plane** —
real part on the horizontal axis, imaginary part on the vertical (the **Argand
plane**). Addition is vector addition; the real magic is **multiplication**.

Multiplying by $i$ **rotates 90°**: $i\,(a+bi) = -b + ai$. Drag $z$ and watch
$i\,z$ stay perpendicular — complex numbers *are* 2D rotations-and-scalings:

```plot
{"title": "z = a + bi in the plane; multiplying by i rotates 90°", "xLabel": "real", "yLabel": "imaginary", "equal": true, "xRange": [-3, 3], "yRange": [-3, 3], "controls": [{"name": "re", "range": [-2.5, 2.5], "value": 2, "label": "real part a"}, {"name": "im", "range": [-2.5, 2.5], "value": 1, "label": "imag part b"}], "vectors": [{"xExpr": "re", "yExpr": "im", "from": [0, 0], "label": "z", "color": "#2563eb"}, {"xExpr": "-im", "yExpr": "re", "from": [0, 0], "label": "i·z", "color": "#dc2626"}]}
```

The **modulus** $|z| = \sqrt{a^2+b^2}$ is its length; the **argument** $\arg z$ is
its angle. These power AC circuits, 2D geometry, and the whole signals toolkit.

**Next:** the polar form and Euler's formula.
