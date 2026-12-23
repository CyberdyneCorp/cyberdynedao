# Newton–Euler equations of motion

We apply the two rigid-body equations from the last course, in the **body
frame**.

## Forces

- **Thrust** acts up along the body: $\vec{F}_T = (0,0,-T)$.
- **Gravity** is simple in the Earth frame but must be rotated into the body
  frame: $\vec{F}_g = m\mathbf{R}^{T}(0,0,g)^{T} = m(-g\sin\theta,\; g\cos\theta\sin\phi,\; g\cos\theta\cos\phi)$.

```vectors
{"title": "Body-frame forces (pitched θ ≈ 35°)", "equal": true, "xRange": [-2, 2], "yRange": [-1.8, 1.8], "vectors": [{"x": 0, "y": 1.5, "label": "thrust T", "color": "#16a34a"}, {"x": 0.86, "y": -1.0, "label": "gravity (Rᵀg)", "color": "#dc2626"}]}
```

The net of these two arrows is what accelerates the body — tilt the thrust and
the horizontal component is exactly what moves the quadrotor sideways.

See it for yourself (world frame): pitching by $\theta$ tilts the thrust, and the
leftover **net force** (purple) gains a horizontal part $T\sin\theta$. That
sideways push is *how a quadrotor accelerates forward* — there is no separate
"forward motor", it simply leans:

```plot
{"title": "Pitch to move: tilting thrust gives a sideways force", "equal": true, "xRange": [-0.6, 2], "yRange": [-1.3, 1.8], "controls": [{"name": "th", "range": [0, 40], "value": 20, "label": "pitch θ (°)"}], "vectors": [{"xExpr": "1.5*sin(rad(th))", "yExpr": "1.5*cos(rad(th))", "from": [0, 0], "label": "thrust T", "color": "#16a34a"}, {"x": 0, "y": -1, "from": [0, 0], "label": "gravity mg", "color": "#dc2626"}, {"xExpr": "1.5*sin(rad(th))", "yExpr": "1.5*cos(rad(th)) - 1", "from": [0, 0], "label": "net force", "color": "#9333ea"}]}
```

## Translational dynamics (Newton, body frame)

$$m\,\dot{\vec{v}} + \vec{\omega}\times m\vec{v} = \vec{F}_T + \vec{F}_g$$

Component-by-component, with $\vec{v}=(u,v,w)$, $\vec{\omega}=(p,q,r)$:

$$m\dot{u} = -mg\sin\theta + m(rv - qw)$$
$$m\dot{v} = \;\;mg\cos\theta\sin\phi + m(pw - ru)$$
$$m\dot{w} = -T + mg\cos\theta\cos\phi + m(qu - pv)$$

The $\vec{\omega}\times m\vec{v}$ terms are the "fictitious" Coriolis/centripetal
forces you get for writing Newton's law in a rotating frame.

## Rotational dynamics (Euler, body frame)

$$\mathbf{I}\,\dot{\vec{\omega}} + \vec{\omega}\times\mathbf{I}\vec{\omega} = \vec{\tau}.$$

With a diagonal inertia $\mathbf{I}=\mathrm{diag}(I_{xx},I_{yy},I_{zz})$:

$$I_{xx}\dot{p} = \tau_\phi + (I_{yy}-I_{zz})\,qr$$
$$I_{yy}\dot{q} = \tau_\theta + (I_{zz}-I_{xx})\,pr$$
$$I_{zz}\dot{r} = \tau_\psi + (I_{xx}-I_{yy})\,pq$$

## Kinematics (tie body rates back to the world)

$$\begin{bmatrix}\dot x\\\dot y\\\dot z\end{bmatrix} = \mathbf{R}\begin{bmatrix}u\\v\\w\end{bmatrix}, \qquad
\begin{bmatrix}\dot\phi\\\dot\theta\\\dot\psi\end{bmatrix} =
\begin{bmatrix}1 & \sin\phi\tan\theta & \cos\phi\tan\theta\\0 & \cos\phi & -\sin\phi\\0 & \sin\phi\sec\theta & \cos\phi\sec\theta\end{bmatrix}\begin{bmatrix}p\\q\\r\end{bmatrix}.$$

## Small-angle (hover) model

Near hover ($\phi,\theta\approx 0$) it decouples into the form used for control:

$$m\ddot z = mg - T,\qquad I_{xx}\ddot\phi = \tau_\phi,\quad I_{yy}\ddot\theta = \tau_\theta,\quad I_{zz}\ddot\psi = \tau_\psi.$$

**Next:** the same equations from energy — the Lagrangian.
