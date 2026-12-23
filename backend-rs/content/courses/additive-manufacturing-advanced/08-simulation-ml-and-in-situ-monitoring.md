
# Simulation, ML and in-situ monitoring

Modern AM closes the loop with **physics simulation**, **machine learning** and
**in-situ sensing**. Build simulators (e.g. the **inherent-strain** method)
predict distortion and residual stress before printing so the geometry can be
**pre-compensated** — warp the CAD by the negative of predicted distortion so it
springs back to nominal.

```mermaid
flowchart LR
  CAD["Build layout"] --> SIM["Thermo-mech / inherent-strain simulation"]
  SIM --> COMP["Pre-compensate geometry"]
  COMP --> PRINT["Print"]
  PRINT --> SENSE["In-situ sensors: melt-pool camera, pyrometer, photodiode"]
  SENSE --> ML["ML anomaly / porosity detection"]
  ML --> FEED["Feedback: flag defects, adapt parameters"]
```

**In-situ monitoring** streams high-rate signals (coaxial melt-pool imaging,
photodiode intensity, layer-wise cameras). A CNN or anomaly model classifies
porosity-prone events; detection accuracy improves with labeled data and tends to
saturate:

```plot
{"title": "Defect-detection accuracy vs labeled training builds", "xLabel": "labeled builds", "yLabel": "detection accuracy", "xRange": [0, 40], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1-0.8*exp(-0.12*x)", "label": "learning curve to a ceiling", "color": "#16a34a"}]}
```

A minimal anomaly flag on melt-pool signals (z-score) plus the distortion
pre-compensation idea in Python:

```python
import numpy as np

def flag_anomalies(signal, k=3.0):
    # Flag melt-pool samples beyond k sigma from the running mean.
    mu, sigma = signal.mean(), signal.std() + 1e-9
    z = (signal - mu) / sigma
    return np.abs(z) > k                    # True where likely a defect event

def precompensate(nodes, predicted_disp, gain=1.0):
    # Warp mesh nodes by the negative predicted distortion (morphing).
    return nodes - gain * predicted_disp    # part springs back toward nominal
```

The frontier: **physics-informed ML** surrogates that replace hours of FE
simulation, closed-loop **feedback control** of laser power per scan, and
**digital twins** of the whole build. These cut qualification cost — the largest
barrier to industrial AM adoption.

**Next:** final knowledge check across DfAM, lattices, TO and build prep.
