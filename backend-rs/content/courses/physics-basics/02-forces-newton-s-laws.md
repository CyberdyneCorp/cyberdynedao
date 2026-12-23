# Forces & Newton's laws

A **force** is a push or pull (a vector, in newtons, N). Newton's three laws
tie forces to motion.

1. **Inertia.** With no net force, velocity stays constant (rest stays at rest).
2. **$\vec{F} = m\vec{a}$.** Net force = mass × acceleration. This is *the*
   equation of dynamics.
3. **Action–reaction.** Every force has an equal and opposite partner.

## Free-body diagrams

The key skill: draw the object, draw every force on it, add them as vectors,
then apply $\sum \vec{F} = m\vec{a}$ per axis.

Common forces:
- **Weight** $\vec{W} = m\vec{g}$ (down, $g \approx 9.81\,\text{m/s}^2$).
- **Normal** $N$ — a surface pushing back, perpendicular to it.
- **Friction** $f \le \mu N$ — opposes sliding.
- **Tension / thrust** — a rope pulls, a rotor pushes.

**Example (hover).** A drone of mass $m$ hovers when rotor thrust balances
weight: $T - mg = m\,a$. Hovering means $a = 0$, so $T = mg$. Thrust above $mg$
makes it climb — that's the whole idea behind the quadrotor course later.

```vectors
{"title": "Free-body diagram: hovering drone", "equal": true, "xRange": [-2, 2], "yRange": [-1.6, 1.6], "vectors": [{"x": 0, "y": 1.2, "from": [0, 0], "label": "T (thrust)", "color": "#16a34a"}, {"x": 0, "y": -1.2, "from": [0, 0], "label": "mg (weight)", "color": "#dc2626"}]}
```

At hover the two arrows are equal and opposite, so the net force is zero.

## On a slope: when does it slide?

Park on a hill or drop a box on a ramp: gravity splits into a part **along** the
slope (which tries to slide it) and a part **into** the slope (held by the
normal force). Friction resists up to $\mu N$, so it slides only when

$$mg\sin\alpha > \mu\,mg\cos\alpha \;\Leftrightarrow\; \tan\alpha > \mu.$$

Tilt the ramp and change the grip $\mu$ — when the red *pull* arrow beats the
blue *friction* arrow, it lets go. (Drawn in the slope's own frame: across = down
the ramp, up = perpendicular.)

```vectors
{"title": "Will it slide? Block on a ramp (slope frame)", "equal": true, "xRange": [-1.4, 1.4], "yRange": [-1.4, 1.2], "controls": [{"name": "a", "range": [0, 60], "value": 25, "label": "ramp angle α (°)"}, {"name": "mu", "range": [0, 1], "value": 0.5, "label": "friction μ"}], "vectors": [{"xExpr": "-sin(rad(a))", "y": 0, "from": [0, 0], "label": "gravity ∥ (pull)", "color": "#dc2626"}, {"xExpr": "mu*cos(rad(a))", "y": 0, "from": [0, 0], "label": "max friction", "color": "#2563eb"}, {"x": 0, "yExpr": "cos(rad(a))", "from": [0, 0], "label": "normal N", "color": "#16a34a"}, {"xExpr": "-sin(rad(a))", "yExpr": "-cos(rad(a))", "from": [0, 0], "label": "weight mg", "color": "#6b7280"}]}
```

This is exactly why an icy road (small $\mu$) is dangerous on even a gentle hill,
and why tyres and climbing shoes chase high friction.

**Next:** energy and momentum — two powerful shortcuts.
