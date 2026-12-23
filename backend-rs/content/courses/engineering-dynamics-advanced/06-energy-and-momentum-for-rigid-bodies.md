
# Energy and momentum for rigid bodies

A rigid body carries both translational and rotational kinetic energy:
$$T=\tfrac12 m v_G^2+\tfrac12 I_G\,\omega^2.$$
The work-energy theorem still applies, now with moments doing work through angle, $U=\int M\,d\theta$. For rolling without slipping the contact friction does *no* work (its point is instantaneously at rest), so energy methods give clean speeds.

Momentum generalizes too: linear momentum $\mathbf p=m\mathbf v_G$ and angular momentum about G, $H_G=I_G\omega$. Angular impulse-momentum, $\int M_G\,dt=I_G\Delta\omega$, handles rotational impacts; about a fixed point or the mass center, with no external angular impulse, $H$ is conserved — the basis of spin-up/spin-down and eccentric-impact analysis.

```mermaid
flowchart LR
  A[Rigid-body methods] --> B[Energy: T = 1/2 m vG^2 + 1/2 IG omega^2]
  A --> C[Linear momentum: p = m vG]
  A --> D[Angular momentum: HG = IG omega]
  B --> E[best for speed vs position]
  C --> F[best for impacts and time]
  D --> F
```

```plot
{"title": "Energy split for a rolling solid cylinder", "xLabel": "speed vG (m/s)", "yLabel": "kinetic energy (J), m=2kg", "xRange": [0,5], "yRange": [0,40], "grid": true, "functions": [{"expr": "0.5*2*x^2", "label": "translational", "color": "#2563eb"}, {"expr": "0.25*2*x^2", "label": "rotational (1/2 of trans)", "color": "#16a34a"}]}
```

**Next:** putting a body on a spring — vibration.
