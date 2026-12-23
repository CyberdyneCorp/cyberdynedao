
# Statistical mechanics of binding

Underneath $K_d$ lies statistical mechanics. The binding constant is a ratio of
configurational integrals over the bound and unbound states. Equivalently, the
binding free energy is a difference in the **potential of mean force** between
the complex and the separated partners, integrated over all configurations:

$$\Delta G_{bind} = -RT \ln\!\left(\frac{Z_{RL}}{Z_R\,Z_L}\,\frac{1}{C^{\circ}V}\right)$$

where the $Z$ are configuration integrals and $C^{\circ}$ is the $1$ M standard
state. The crucial point: $\Delta G$ depends on the **free energy** of each
ensemble, not a single minimum-energy pose. Enthalpic depth can be offset by a
narrow, entropically poor well.

```mermaid
flowchart LR
  E["Ensemble of R, L, RL states"] --> B["Boltzmann weights exp(−E/kT)"]
  B --> P["Partition functions Z_R, Z_L, Z_RL"]
  P --> G["ΔG = −RT ln(Z_RL/(Z_R Z_L)) + standard-state term"]
```

The Boltzmann factor governs how states are populated, so high-energy poses still
contribute if they are numerous:

```plot
{"title": "Boltzmann weight vs energy (kT = 1)", "xLabel": "energy above minimum (kT)", "yLabel": "relative population", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "exp(−E/kT)", "color": "#2563eb"}]}
```

This ensemble view is why rigorous methods sample many configurations rather than
scoring one pose.

**Next:** the force fields that score those configurations.
