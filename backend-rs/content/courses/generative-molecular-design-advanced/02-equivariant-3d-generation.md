
# Equivariant 3D generation

Many properties (binding, energy) depend on **3D geometry**, so we generate
atomic coordinates, not just connectivity. The physics is invariant to
**rotations, translations and reflections** ($E(3)$/$SE(3)$): a rotated molecule
is the same molecule. A naive coordinate network would have to *learn* this
symmetry from data; **equivariant networks** build it in.

**E(3)-equivariant GNNs** (e.g. **EGNN**) update coordinates using only
distances and relative vectors, so the output rotates exactly as the input does.
Combined with diffusion this gives **E(3)-equivariant diffusion models** like
**EDM**, which diffuse atom types and 3D positions jointly to generate valid 3D
molecules.

```mermaid
flowchart TB
  NOISE["Noisy atoms (types + 3D coords)"] --> EGNN["E(3)-equivariant denoiser"]
  EGNN --> STEP["Reverse diffusion step"]
  STEP --> CHECK{"t = 0?"}
  CHECK -->|no| EGNN
  CHECK -->|yes| MOL3D["3D molecule (coords + bonds)"]
```

Equivariance is a strong **inductive bias**: by not wasting capacity learning
symmetry, these models reach good geometry with far less data and generalize to
unseen orientations. Empirically, sample quality (e.g. fraction with valid,
stable geometry) climbs much faster per training example than for non-equivariant
baselines.

```plot
{"title": "Stable-geometry rate vs training data (equivariant vs not)", "xLabel": "training data (relative)", "yLabel": "fraction stable", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-2)))", "label": "equivariant", "color": "#16a34a"}, {"expr": "1/(1+exp(-(x-6)))", "label": "non-equivariant", "color": "#dc2626"}]}
```

**Next:** designing molecules for a specific protein pocket.
