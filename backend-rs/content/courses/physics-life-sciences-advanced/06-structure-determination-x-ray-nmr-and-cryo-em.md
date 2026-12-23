
# Structure determination: X-ray, NMR and cryo-EM

Knowing a macromolecule's atomic structure is half of understanding its function.
Three experimental pillars dominate, complemented by computation.

```mermaid
flowchart LR
  A[Purified macromolecule] --> B[X-ray crystallography]
  A --> C[Solution NMR]
  A --> D[Cryo-EM]
  B --> E[Atomic coordinates / PDB]
  C --> E
  D --> E
  E --> F[Mechanism, drug design, validation]
```

**X-ray crystallography** reads the diffraction of a crystal; the intensities
give amplitudes but not phases — the famous *phase problem*, solved by molecular
replacement or anomalous scattering. **NMR** works in solution and uniquely
reports dynamics, but is limited to smaller proteins. **Cryo-EM** (Nobel 2017)
flash-freezes single particles and averages tens of thousands of noisy images;
the **resolution revolution** from direct electron detectors now reaches near
atomic resolution for large complexes that never crystallise.

Resolution improves as roughly $1/\sqrt{N}$ with the number $N$ of averaged
particles — the statistical engine behind cryo-EM.

```plot
{"title": "Cryo-EM: resolution gain from particle averaging", "xLabel": "particles averaged (×10k)", "yLabel": "relative SNR", "xRange": [0, 10], "yRange": [0, 4], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "SNR ∝ sqrt(N)", "color": "#2563eb"}]}
```

**Next:** the statistical physics of how chains fold.
