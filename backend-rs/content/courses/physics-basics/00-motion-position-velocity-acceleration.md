# Motion: position, velocity, acceleration

Physics starts by describing **how things move**, before asking *why*. Three
quantities do almost all the work.

- **Position** $x(t)$ — where something is, as a function of time.
- **Velocity** $v = \dfrac{dx}{dt}$ — how fast position changes (the slope of $x$ vs $t$).
- **Acceleration** $a = \dfrac{dv}{dt} = \dfrac{d^2x}{dt^2}$ — how fast velocity changes.

The dot is shorthand for a time derivative: $\dot{x} = v$, $\ddot{x} = a$.
You'll see dots everywhere once we hit dynamics.

## Constant acceleration

If $a$ is constant (e.g. gravity near the ground, $a = -g$), integrating gives
the equations everyone memorises:

$$v(t) = v_0 + a\,t, \qquad x(t) = x_0 + v_0 t + \tfrac{1}{2} a\,t^2.$$

**Example.** Drop a ball ($v_0 = 0$, $a = -g = -9.81\,\text{m/s}^2$). After
$t = 1\,\text{s}$ it has fallen $\tfrac{1}{2}g t^2 \approx 4.9\,\text{m}$.

```plot
{"title": "Dropped ball: distance fallen vs time", "xLabel": "t (s)", "yLabel": "fallen (m)", "xRange": [0, 2], "functions": [{"expr": "0.5*9.81*x^2", "label": "½ g t²"}]}
```

The curve steepens — that upward bend *is* the (constant) acceleration.

Press **Play** below and watch two balls leave the same start. The blue one
moves at *constant velocity* (equal steps), the red one *accelerates* (steps
grow). Drag the slider to scrub time by hand; the dashed lines are the trails.

```plot
{"title": "Constant velocity vs constant acceleration", "xLabel": "x (m)", "yLabel": "lane", "xRange": [0, 10], "yRange": [0, 3], "grid": true, "animate": {"param": "t", "range": [0, 5], "label": "time t (s)"}, "points": [{"xExpr": "1.6*t", "y": 2, "label": "constant v", "color": "#2563eb", "size": 7, "trail": true}, {"xExpr": "0.32*t^2", "y": 1, "label": "constant a", "color": "#dc2626", "size": 7, "trail": true}]}
```

Both reach $x = 8\,\text{m}$ at $t = 5\,\text{s}$, but the accelerating ball
starts behind and overtakes — the area under *its* velocity line is the same,
just shaped differently.

## A real throw: projectile motion

Now combine the two at once: a thrown ball moves at **constant velocity**
sideways *and* **constant acceleration** ($-g$) downward. Drag the launch speed
$v_0$ and the angle, then press **Play** — the dashed trail is the parabola of a
basketball shot, a soccer free-kick, or a water fountain.

```plot
{"title": "Throwing a ball (projectile)", "xLabel": "x (m)", "yLabel": "height (m)", "xRange": [0, 40], "yRange": [0, 16], "animate": {"param": "t", "range": [0, 3], "label": "time (s)"}, "controls": [{"name": "v0", "range": [5, 25], "value": 18, "label": "launch speed v₀ (m/s)"}, {"name": "ang", "range": [10, 80], "value": 45, "label": "angle α (°)"}], "points": [{"xExpr": "v0*cos(rad(ang))*t", "yExpr": "max(0, v0*sin(rad(ang))*t - 0.5*9.81*t^2)", "label": "ball", "color": "#dc2626", "size": 7, "trail": true}]}
```

An angle near **45°** gives the longest range (ignoring air) — which is why
long-jumpers and shot-putters launch at roughly that angle.

## Vectors

In 2D/3D, position/velocity/acceleration are **vectors** — they have direction.
$\vec{r} = (x, y, z)$, and each component obeys the rules above independently.
A car turning at constant speed is still *accelerating*, because the direction
of $\vec{v}$ changes.

**Next:** what makes velocity change — forces.
