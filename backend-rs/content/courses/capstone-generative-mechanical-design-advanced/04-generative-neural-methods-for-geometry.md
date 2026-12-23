
# Generative neural methods for geometry

Beyond surrogates, deep-generative models now propose geometry itself. Trained on
libraries of optimized structures, they output candidate designs conditioned on
loads and constraints — often near-feasible in a single forward pass, then
polished by a few classical optimization steps.

```mermaid
flowchart LR
  COND["Conditions: loads, BCs, volfrac"] --> GEN["Generative model (GAN / diffusion / VAE)"]
  GEN --> CAND["Candidate density field"]
  CAND --> REFINE["Few SIMP steps to enforce physics"]
  REFINE --> FEA["FEA verify"]
```

Families in use:

- **cGANs / diffusion models** learn the distribution of optimal topologies and
  sample new ones; diffusion gives diverse, high-resolution fields.
- **Variational autoencoders** give a smooth latent space you can optimize *in*,
  turning shape search into low-dimensional continuous search.
- **Neural reparameterisation / implicit fields (DeepSIMP, neural SDFs)**
  represent the density as a network and optimize its weights with the FEA
  gradient — resolution-independent, smooth geometry.

The decisive caveat: generative output is a **prior**, never a guarantee. It can
violate equilibrium or a stress limit, so every candidate is re-checked by FEA
before acceptance. The value is speed and diversity, not correctness.

```python
import numpy as np

def latent_search(decode, objective, dim=8, steps=40, lr=0.1):
    # Optimize a design inside a VAE latent space via finite-diff gradients.
    z = np.zeros(dim)
    for _ in range(steps):
        g = np.zeros(dim)
        f0 = objective(decode(z))
        for i in range(dim):
            dz = np.zeros(dim); dz[i] = 1e-3
            g[i] = (objective(decode(z + dz)) - f0) / 1e-3
        z -= lr * g
    return decode(z)
```

**Next:** lattice infill for lightweight stiffness.
