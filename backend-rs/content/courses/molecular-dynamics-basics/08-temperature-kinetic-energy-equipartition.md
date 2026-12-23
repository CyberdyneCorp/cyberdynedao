
# Temperature, kinetic energy & equipartition

In MD, **temperature is not an input — it is measured** from how fast atoms move.
The instantaneous kinetic energy is

$$E_K = \sum_{i=1}^{N} \tfrac{1}{2} m_i v_i^2,$$

and the **equipartition theorem** assigns $\tfrac{1}{2}k_B T$ of energy to each
quadratic degree of freedom. For $N_f$ degrees of freedom (about $3N$ minus
constraints),

$$T = \frac{2 E_K}{N_f k_B}.$$

At equilibrium, atomic speeds follow the **Maxwell–Boltzmann distribution**, so
heavy atoms move slowly and light atoms fast at the same temperature. Initial
velocities are usually drawn from this distribution at the target $T$; the system
then **equilibrates** before data collection. Because $T$ comes from kinetic
energy, controlling temperature means controlling velocities — the job of a
**thermostat**, introduced in the next course.

Mean kinetic energy rises linearly with temperature (equipartition):

```plot
{"title": "Average kinetic energy vs temperature", "xLabel": "temperature T (relative)", "yLabel": "average E_K per atom", "xRange": [0, 10], "yRange": [0, 15], "grid": true, "functions": [{"expr": "1.5*x", "label": "E_K = (3/2) k_B T", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  V["Atomic velocities"] --> EK["Kinetic energy E_K"]
  EK --> T["Instantaneous T = 2 E_K / (N_f k_B)"]
  T --> MB["Maxwell-Boltzmann at equilibrium"]
```

**Next:** test your grasp of the MD fundamentals.
