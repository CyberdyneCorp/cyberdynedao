# The root locus

As you increase a single gain $K$, the closed-loop poles **trace paths** through
the $s$-plane. The **root locus** is that map - Walter Evans' 1948 gift to
designers. It answers: *what does cranking the gain do to my dynamics, and when
do I lose stability?*

For the plant $G(s) = \dfrac{1}{s(s+2)}$ with gain $K$, the closed-loop poles
solve $s^2 + 2s + K = 0$. They start at the open-loop poles ($s=0$ and $s=-2$),
move toward each other, meet at $s=-1$, then split vertically as a **complex
pair** - more gain means faster *and* more oscillatory. Drag $K$:

```plot
{"title": "Root locus of 1/(s(s+2)): closed-loop poles vs gain K", "xLabel": "Re(s)", "yLabel": "Im(s)", "xRange": [-3, 1], "yRange": [-3, 3], "grid": true, "controls": [{"name": "K", "range": [1, 10], "value": 2, "label": "gain K (>=1: complex poles)"}], "points": [{"x": 0, "y": 0, "label": "open-loop pole", "color": "#94a3b8", "size": 7}, {"x": -2, "y": 0, "label": "open-loop pole", "color": "#94a3b8", "size": 7}, {"xExpr": "-1", "yExpr": "sqrt(K-1)", "label": "closed-loop pole", "color": "#dc2626", "size": 9}, {"xExpr": "-1", "yExpr": "-sqrt(K-1)", "label": "closed-loop pole", "color": "#dc2626", "size": 9}]}
```

The poles ride the vertical line $\mathrm{Re}(s) = -1$: settling time stays the
same while overshoot grows with $K$. Different plants give very different loci -
that shape *is* the design insight.

```matlab
G = tf(1, [1 2 0]);         % 1 / (s(s+2))
rlocus(G)                   % draws the locus; click to read off K
```

```python
import numpy as np
K = np.linspace(0, 10, 200)
# closed-loop poles = roots of s^2 + 2s + K for each K:
poles = np.array([np.roots([1, 2, k]) for k in K])
```

> **Practical insight:** the root locus tells you *how* to add dynamics. A
> **lead** compensator bends the locus left (more damping/speed); a **lag** lifts
> low-frequency gain (less steady-state error). PID is a lead-lag in disguise.

**Next:** the frequency-domain view - Bode, Nyquist, and margins.
