
# Physics-informed neural networks

A **physics-informed neural network (PINN)** represents the solution
$u(\mathbf{x},t)$ as a neural network and trains it so that the **PDE residual**
is driven to zero — derivatives come for free from automatic differentiation. For
a PDE $\mathcal{N}[u]=0$, the loss combines data, boundary/initial conditions, and
the residual at collocation points:

$$L = L_{\text{data}} + L_{\text{BC}} + \lambda\,\frac{1}{M}\sum_{j=1}^{M}\bigl|\mathcal{N}[u_\theta](\mathbf{x}_j,t_j)\bigr|^2.$$

This lets PINNs solve forward and inverse problems with little or no labelled data,
and naturally handles irregular domains. The combined residual loss decays during
training:

```plot
{"title": "PINN residual loss vs epoch", "xLabel": "epoch (x1000)", "yLabel": "residual loss", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.45*x) + 0.02", "label": "PDE residual loss", "color": "#dc2626"}]}
```

```python
import torch
def pde_residual(net, x, t):
    x.requires_grad_(True); t.requires_grad_(True)
    u = net(torch.cat([x, t], 1))
    u_t = torch.autograd.grad(u, t, torch.ones_like(u), create_graph=True)[0]
    u_x = torch.autograd.grad(u, x, torch.ones_like(u), create_graph=True)[0]
    u_xx = torch.autograd.grad(u_x, x, torch.ones_like(u_x), create_graph=True)[0]
    return u_t - nu * u_xx          # heat/diffusion residual = 0
```

```mermaid
flowchart LR
  N["Neural net u_theta(x,t)"] --> AD["Autodiff: u_t, u_x, u_xx"]
  AD --> R["PDE residual N[u]"]
  R --> L["Loss = data + BC + residual"]
  L --> O["Optimise theta"]
  O --> N
```

**Next:** learning the solution operator itself.
