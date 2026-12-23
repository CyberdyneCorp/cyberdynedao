# Energy & momentum

Forces tell you *instantaneous* acceleration; **energy** and **momentum** are
conserved quantities that often let you skip the play-by-play.

## Work and kinetic energy

**Work** is force applied over a distance: $W = \vec{F}\cdot\vec{d}$. It changes
**kinetic energy** $K = \tfrac{1}{2} m v^2$:

$$W_{\text{net}} = \Delta K = \tfrac{1}{2} m v_f^2 - \tfrac{1}{2} m v_i^2.$$

## Potential energy & conservation

Near Earth, gravitational **potential energy** is $U = m g h$. With no friction,
the total $E = K + U$ is **conserved**:

$$\tfrac{1}{2} m v^2 + m g h = \text{constant}.$$

**Example.** Drop from height $h$: all $U$ becomes $K$, so
$v = \sqrt{2gh}$ — no need to track time.

A **pendulum** shows the trade live. At the ends of the swing the bob is all
potential; at the bottom it is all kinetic — the total stays fixed. Press
**Play** and watch the arc:

```plot
{"title": "Pendulum: a swing trading energy", "equal": true, "xRange": [-2, 2], "yRange": [-2, 0.3], "animate": {"param": "t", "range": [0, 6.283], "label": "time"}, "vectors": [{"xExpr": "1.6*sin(0.6*cos(t))", "yExpr": "-1.6*cos(0.6*cos(t))", "from": [0, 0], "color": "#6b7280", "label": "rod"}], "points": [{"xExpr": "1.6*sin(0.6*cos(t))", "yExpr": "-1.6*cos(0.6*cos(t))", "label": "bob", "color": "#dc2626", "size": 8, "trail": true}]}
```

The same energies, plotted against time, cross like a seesaw — when one peaks
the other vanishes, and they always sum to 1:

```plot
{"title": "Energy trade: KE ↔ PE (sums to a constant)", "xLabel": "time", "yLabel": "fraction of total E", "xRange": [0, 6.283], "yRange": [0, 1.05], "functions": [{"expr": "(1 - cos(0.6*cos(x))) / (1 - cos(0.6))", "label": "potential PE", "color": "#2563eb"}, {"expr": "1 - (1 - cos(0.6*cos(x))) / (1 - cos(0.6))", "label": "kinetic KE", "color": "#dc2626"}]}
```

A playground swing, a wrecking ball and a roller coaster all run on this trade:
height becomes speed and back again.

> This energy view (kinetic minus potential) is exactly what the **Lagrangian**
> method generalises later — so this idea reappears at the top of the track.

## Momentum

**Momentum** $\vec{p} = m\vec{v}$. Newton's 2nd law is really
$\vec{F} = \dfrac{d\vec{p}}{dt}$, and with no external force, total momentum is
conserved (collisions, rocket/propeller thrust). The rotational cousin —
**angular momentum** — drives the next course.

**Next:** test what you've learned.
