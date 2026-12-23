# Polar form & Euler's formula

Write a complex number by **length and angle**: $z = r\,e^{i\theta}$, where
**Euler's formula** gives $e^{i\theta} = \cos\theta + i\sin\theta$. Then
multiplication is dead simple — **multiply the lengths, add the angles**:

$$r_1 e^{i\theta_1}\cdot r_2 e^{i\theta_2} = r_1 r_2\,e^{i(\theta_1+\theta_2)}.$$

Euler's identity $e^{i\pi} + 1 = 0$ falls straight out. The **$n$-th roots of
unity** are $e^{2\pi i k/n}$ — equally spaced points on the unit circle. Here are
the 6 sixth-roots, with the phasor $e^{i\theta}$ sweeping between them (press
**Play**):

```plot
{"title": "Roots of unity on the circle; e^{iθ} sweeping", "equal": true, "xRange": [-1.4, 1.4], "yRange": [-1.4, 1.4], "animate": {"param": "t", "range": [0, 6.283], "label": "θ"}, "parametric": [{"x": "cos(s)", "y": "sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "unit circle"}], "points": [{"x": 1, "y": 0, "color": "#2563eb", "size": 7}, {"x": 0.5, "y": 0.866, "color": "#2563eb", "size": 7}, {"x": -0.5, "y": 0.866, "color": "#2563eb", "size": 7}, {"x": -1, "y": 0, "color": "#2563eb", "size": 7}, {"x": -0.5, "y": -0.866, "color": "#2563eb", "size": 7}, {"x": 0.5, "y": -0.866, "color": "#2563eb", "size": 7}], "vectors": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "from": [0, 0], "label": "e^{iθ}", "color": "#dc2626"}]}
```

Roots of unity are the backbone of the **FFT**; the polar view turns calculus on
sinusoids into algebra — the reason engineers reach for complex exponentials.

**Next:** functions of a complex variable.
