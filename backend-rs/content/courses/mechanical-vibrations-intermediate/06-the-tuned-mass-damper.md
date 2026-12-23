
# The tuned mass damper

When you cannot move a structure's resonance away from the excitation, **add a small auxiliary system** tuned to absorb the energy. A **tuned mass damper (TMD)** — also dynamic vibration absorber — attaches a secondary mass $m_2$, spring $k_2$ and damper $c_2$ to the primary system.

For an undamped absorber tuned exactly to the disturbance ($\omega_2=\sqrt{k_2/m_2}=\omega$), the primary mass can be driven to *zero* steady amplitude: the absorber moves out of phase and its spring force cancels the applied force. In practice some damping is added and the absorber is tuned by **Den Hartog's optimum**: for mass ratio $\mu=m_2/m_1$,
$$\frac{\omega_2}{\omega_1}=\frac{1}{1+\mu}, \qquad \zeta_{opt}=\sqrt{\frac{3\mu}{8(1+\mu)^3}}.$$
Famous installations: the 660-tonne pendulum TMD in Taipei 101, and TMDs on the Millennium Bridge after its 2000 lateral-sway problem.

```mermaid
flowchart TB
  G[Disturbance F cos wt] --> M1[Primary m1 k1]
  M1 --> M2[Absorber m2 k2 c2]
  M2 -->|out-of-phase force| M1
```

```python
import numpy as np
mu = 0.05                                  # 5% mass ratio
f_ratio = 1/(1+mu)                         # optimal tuning
zeta_opt = np.sqrt(3*mu/(8*(1+mu)**3))     # Den Hartog
print(f"tune absorber to {f_ratio:.3f} x w1, zeta_opt={zeta_opt:.3f}")
```

**Next:** measuring damping and natural frequency in the lab.
