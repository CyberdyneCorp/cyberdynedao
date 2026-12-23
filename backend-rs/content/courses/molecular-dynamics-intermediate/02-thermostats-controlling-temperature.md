
# Thermostats: controlling temperature

A **thermostat** holds the average temperature at a target by adjusting atomic
velocities. The simplest is **velocity rescaling**, which multiplies all
velocities by $\lambda=\sqrt{T_0/T}$; the **Berendsen** thermostat does this
weakly with a coupling time $\tau$:

$$\frac{dT}{dt} = \frac{T_0 - T}{\tau}.$$

Berendsen equilibrates fast but **suppresses fluctuations**, so it does not
generate a true canonical ensemble — fine for warm-up, wrong for production. For
correct NVT sampling use **Nosé–Hoover** (an extended-system method that adds a
fictitious thermostat variable with its own equation of motion) or
**velocity-rescale (v-rescale / CSVR)**, which adds a stochastic term so the
kinetic energy distribution is exactly canonical. **Langevin dynamics** couples
each atom to a friction-plus-random-force bath.

Berendsen coupling relaxes the temperature exponentially toward the target:

```plot
{"title": "Temperature relaxation under a thermostat", "xLabel": "time (ps)", "yLabel": "temperature (K, offset from target)", "xRange": [0, 10], "yRange": [0, 50], "grid": true, "functions": [{"expr": "50*exp(-0.5*x)", "label": "T - T0 ~ exp(-t/tau)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  KE["Measured kinetic energy -> T"] --> CMP["Compare to target T0"]
  CMP --> ADJ["Scale velocities"]
  ADJ -->|"Berendsen: weak, no true canonical"| KE
  ADJ -->|"Nose-Hoover / v-rescale: correct NVT"| KE
```

**Next:** controlling pressure with barostats.
