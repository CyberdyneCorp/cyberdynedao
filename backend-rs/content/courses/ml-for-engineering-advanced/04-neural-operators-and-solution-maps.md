
# Neural operators and solution maps

A PINN solves one problem instance. A **neural operator** learns the *mapping
between function spaces* — e.g. from a coefficient field or boundary condition to
the full solution field — so a trained model generalises across many instances in
a single forward pass. The **Fourier Neural Operator (FNO)** parameterises a
global convolution in the spectral domain, making it discretisation-invariant and
remarkably efficient on parametric PDEs.

```mermaid
flowchart LR
  A["Input function a(x): e.g. permeability"] --> P["Lift to channels"]
  P --> FL["Fourier layers: FFT - linear - iFFT + local conv"]
  FL --> Q["Project"]
  Q --> U["Output function u(x): solution field"]
```

Once trained, a neural operator evaluates a new case far faster than a solver, and
test error falls as the training set of solved instances grows:

```plot
{"title": "Neural-operator test error vs training instances", "xLabel": "training PDE instances (x100)", "yLabel": "relative L2 error", "xRange": [1, 20], "yRange": [0, 0.3], "grid": true, "functions": [{"expr": "0.4/sqrt(x)", "label": "error ~ 1/sqrt(N)", "color": "#dc2626"}]}
```

```python
import torch.nn as nn
class SpectralConv1d(nn.Module):
    def __init__(self, cin, cout, modes):
        super().__init__()
        self.modes = modes
        self.w = nn.Parameter(torch.randn(cin, cout, modes, dtype=torch.cfloat))
    def forward(self, x):
        xf = torch.fft.rfft(x)                       # to spectral domain
        out = torch.zeros_like(xf)
        out[..., :self.modes] = torch.einsum(
            "bix,iox->box", xf[..., :self.modes], self.w)
        return torch.fft.irfft(out, n=x.size(-1))    # back to physical
```

**Next:** optimising designs with a budget — Bayesian optimization.
