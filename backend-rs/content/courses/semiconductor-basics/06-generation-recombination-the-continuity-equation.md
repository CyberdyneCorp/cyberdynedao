# Generation, recombination & the continuity equation

Carriers are not permanent. They are **generated** (an electron-hole pair is
created) and **recombine** (a pair annihilates). The balance of the two, plus the
transport from the last lesson, is bookkept by the **continuity equation** -- the
master equation of device physics.

## Generation and recombination

- **Generation** $G$: thermal energy, light (a photon with $h\nu > E_g$), or
  impact ionisation lifts an electron across the gap, making a pair.
- **Recombination** $R$: an electron falls back into a hole. In silicon this is
  usually **Shockley-Read-Hall** (via trap states), set by the **minority-carrier
  lifetime** $\tau$.

Inject excess carriers $\Delta n$ and, left alone, they decay exponentially back
to equilibrium with that lifetime:

$$\Delta n(t) = \Delta n_0\,e^{-t/\tau}.$$

Slide the lifetime and watch the decay speed change:

```plot
{"title": "Excess-carrier recombination decay (slide lifetime tau)", "xLabel": "time (microseconds)", "yLabel": "excess carriers (normalized)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "tau", "range": [0.5, 5], "value": 2, "label": "minority lifetime tau (us)"}], "functions": [{"expr": "exp(-x/tau)", "label": "excess Dn(t) = exp(-t/tau)"}]}
```

A carrier diffuses an average **diffusion length** $L = \sqrt{D\tau}$ before it
recombines -- the length scale that sets a diode's stored charge and a solar
cell's collection efficiency.

## The continuity equation

Track the carrier density in a slab: it changes by what **flows in/out** (the
divergence of current) plus what is **generated minus recombined**:

$$\frac{\partial n}{\partial t} = \frac{1}{q}\frac{\partial J_n}{\partial x} + G - R.$$

```mermaid
flowchart LR
  IN["carriers drift/diffuse IN"] --> BOX["slab dx"]
  GEN["generation G"] --> BOX
  BOX --> OUT["carriers drift/diffuse OUT"]
  BOX --> REC["recombination R"]
```

Combine the continuity equation with drift+diffusion and you get the
**minority-carrier diffusion equation**, whose steady-state solution is the
exponential profile from the last lesson. Every analytic device model -- the
Shockley diode, the BJT, the solar cell -- is this equation solved with the right
boundary conditions.

## Real-world hook

- **Photodiodes / solar cells**: photogeneration $G$ is the signal; you want long
  $\tau$ and $L$ so generated carriers reach the junction before recombining.
- **LEDs**: you want fast *radiative* recombination (every recombination emits a
  photon).
- **Fast switching diodes**: you want *short* $\tau$ so stored charge clears
  quickly (reverse recovery).

```matlab
tau = 2e-6; Dn = 35;            % lifetime, diffusion coeff (cm^2/s)
L = sqrt(Dn*tau);               % diffusion length (cm)
```

```python
import numpy as np
tau, Dn = 2e-6, 35              # lifetime, diffusion coeff
L = np.sqrt(Dn*tau)             # diffusion length
```

**Next:** put n and p together -- the PN junction.
