# Generating new candidate molecules

Screening searches a fixed library; **generative design** invents new molecules
optimized toward your objective. The families you can use in the capstone:

- **Autoregressive SMILES / SELFIES** models build strings token by token;
  SELFIES guarantees every output is a valid molecule.
- **Variational autoencoders (VAEs)** learn a continuous latent space where you
  can optimize and interpolate.
- **Graph and diffusion models** build the molecular graph or 3D coordinates
  directly.

You steer generation toward high predicted $pIC_{50}$ while constraining
**validity**, **novelty**, and **synthetic accessibility (SA score)** — the
guards against the model proposing unmakeable, adversarial structures.

```mermaid
flowchart LR
  Seed[Known actives] --> Train[Train generator]
  Train --> Gen[Sample candidates]
  Gen --> Filter[Validity + SA + novelty]
  Filter --> Pred[Score with QSAR]
  Pred --> Loop[Feed best into DMTA]
```

Property gains saturate as you push optimization — and an over-optimized oracle
invites **reward hacking**, so generated molecules still go through the same
docking and validation gates as screened ones.

```plot
{"title": "Generated-property gains saturate", "xLabel": "optimization steps (x10)", "yLabel": "predicted property", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "property", "color": "#16a34a"}]}
```

**Next:** reading the metrics that decide if each stage worked.
