# Drug-likeness and the Rule of Five

Most orally administered drugs share physicochemical traits. **Lipinski's Rule
of Five** flags poor oral absorption when **two or more** of these limits are
violated:

- molecular weight $\le 500$ Da
- $\log P \le 5$ (lipophilicity)
- hydrogen-bond donors $\le 5$
- hydrogen-bond acceptors $\le 10$

Veber's rules add **rotatable bonds $\le 10$** and **TPSA $\le 140\ \text{Å}^2$**
for good bioavailability. These are coarse filters, not laws — many approved
drugs (especially antibiotics and natural products) break them.

```plot
{"title": "Oral absorption falls as lipophilicity grows", "xLabel": "logP", "yLabel": "relative absorption", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "absorption", "color": "#dc2626"}]}
```

AI uses these descriptors as features and also learns subtler patterns from data
that simple rules miss.

```mermaid
flowchart LR
  M[Candidate molecule] --> D[Compute MW, logP, HBD, HBA]
  D --> R{2+ rules broken?}
  R -->|Yes| Flag[Likely poor oral absorption]
  R -->|No| Pass[Drug-like]
```

**Next:** the ADMET properties that decide a drug's fate in the body.
