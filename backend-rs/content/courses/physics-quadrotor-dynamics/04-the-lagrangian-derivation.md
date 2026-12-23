# The Lagrangian derivation

Newton–Euler tracks forces and that pesky $\vec\omega\times$ term. The
**Lagrangian** method instead uses **energy** and generalised coordinates — and
the constraint terms appear automatically.

## The recipe

1. Pick **generalised coordinates** $\mathbf{q}$. For a quadrotor:
   $\mathbf{q} = (x, y, z, \phi, \theta, \psi)$.
2. Write the **kinetic energy** $T_{\text{kin}}$ and **potential energy** $V$.
3. Form the **Lagrangian** $\mathcal{L} = T_{\text{kin}} - V$.
4. Apply the **Euler–Lagrange equation** for each coordinate $q_i$:

$$\frac{d}{dt}\!\left(\frac{\partial \mathcal{L}}{\partial \dot q_i}\right) - \frac{\partial \mathcal{L}}{\partial q_i} = Q_i,$$

where $Q_i$ is the generalised (non-conservative) force/torque on $q_i$ —
here, thrust and rotor moments.

## Energies for the quadrotor

Translational + rotational kinetic energy, gravitational potential ($z$ down):

$$T_{\text{kin}} = \tfrac{1}{2} m\,(\dot x^2 + \dot y^2 + \dot z^2) + \tfrac{1}{2}\,\vec\omega^{T}\mathbf{I}\,\vec\omega, \qquad V = -m g z.$$

It helps to *see* a potential. Below is a 2D potential well
$V(x,y) = x^2 + y^2$ as a 3D surface — **rotate and tilt it** with the sliders.
A ball released anywhere rolls *downhill* (along $-\nabla V$) toward the
minimum at the bottom; that gradient is exactly the conservative force the
Lagrangian bookkeeps for you.

```plot
{"mode": "3d", "title": "A potential well V(x,y) = x² + y²", "xRange": [-3, 3], "yRange": [-3, 3], "zRange": [0, 18], "azimuth": 35, "elevation": 28, "zLabel": "V", "surfaces": [{"expr": "x^2 + y^2", "color": "#2563eb"}]}
```

## Translation

$\mathcal{L}$ depends on $\dot x,\dot y,\dot z$ and (through $V$) on $z$:

$$\frac{d}{dt}(m\dot x) = F_x,\quad \frac{d}{dt}(m\dot y) = F_y,\quad \frac{d}{dt}(m\dot z) + mg = F_z,$$

i.e. $m\ddot{\vec r} = \mathbf{R}(0,0,-T)^T + (0,0,mg)^T$ — **the same translational
EOM**, now in world coordinates.

## Rotation

Carrying the attitude kinetic energy through Euler–Lagrange reproduces, after
simplification, Euler's equations:

$$\mathbf{I}\dot{\vec\omega} + \vec\omega\times\mathbf{I}\vec\omega = \vec\tau.$$

The gyroscopic $\vec\omega\times\mathbf{I}\vec\omega$ term — added "by hand" in
Newton–Euler — here **falls out of the derivatives**. That's the Lagrangian
payoff: no free-body diagrams, no fictitious forces, just energy.

**Next:** the Hamiltonian view.
