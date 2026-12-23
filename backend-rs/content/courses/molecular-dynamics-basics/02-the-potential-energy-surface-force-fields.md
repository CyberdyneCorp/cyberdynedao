
# The potential energy surface & force fields

The heart of MD is the **potential energy function** $U(\mathbf{r})$, also called
the **force field**. A classical biomolecular force field (AMBER, CHARMM, OPLS,
GROMOS) splits energy into bonded and non-bonded terms:

$$U = \sum_{\text{bonds}} \tfrac{1}{2} k_b (r-r_0)^2 + \sum_{\text{angles}} \tfrac{1}{2} k_\theta (\theta-\theta_0)^2 + \sum_{\text{dihedrals}} \tfrac{V_n}{2}\big(1+\cos(n\phi-\gamma)\big) + U_{\text{nonbonded}}.$$

Bonds and angles are stiff harmonic springs; **dihedrals** are periodic torsion
terms that encode rotational preferences. The **non-bonded** part — van der Waals
and electrostatics — is the most expensive because it couples every pair of
atoms. The parameters ($k_b$, $r_0$, partial charges, Lennard-Jones radii) are
fit to quantum chemistry and experiment.

A harmonic bond energy is a parabola centred on the equilibrium length:

```plot
{"title": "Harmonic bond potential", "xLabel": "bond length r (relative to r0)", "yLabel": "energy (relative)", "xRange": [-3, 3], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x^2", "label": "U = (1/2) k (r - r0)^2", "color": "#2563eb"}]}
```

```mermaid
flowchart TB
  U["Force field U"] --> B["Bonded terms"]
  U --> NB["Non-bonded terms"]
  B --> BO["bonds"]
  B --> AN["angles"]
  B --> DI["dihedrals"]
  NB --> VDW["van der Waals (Lennard-Jones)"]
  NB --> EL["electrostatics (Coulomb)"]
```

**Next:** the Lennard-Jones and Coulomb interactions in detail.
