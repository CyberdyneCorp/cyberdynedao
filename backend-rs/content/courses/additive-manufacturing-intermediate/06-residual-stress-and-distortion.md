
# Residual stress and distortion

Localized melting and fast cooling make each new layer **shrink** while clamped
by the solid below. The **thermal gradient mechanism (TGM)** leaves the part in
self-equilibrated **residual stress** that can warp it, crack it, or peel it off
the plate. A first estimate of the thermally induced strain is:

$$\varepsilon_{th} = \alpha \, \Delta T,$$

and the locked-in stress approaches yield, $\sigma_{res} \lesssim \sigma_y$, near
fused regions. Distortion grows with part footprint and reduces with stiffer
support / scan strategy.

```mermaid
flowchart LR
  MELT["Hot layer expands then is cooled"] --> SHRINK["Contracts, restrained by layer below"]
  SHRINK --> TENS["Tensile residual stress at top"]
  TENS --> WARP["Warping / curling / plate peel"]
  WARP --> MIT["Mitigate: scan rotation, preheat, supports, stress relief"]
```

Stress accumulates with the number of deposited layers before relaxation; a
simple lumped model shows it building toward a saturation set by yield:

```plot
{"title": "Residual stress build-up vs deposited layers", "xLabel": "layers deposited", "yLabel": "residual stress (MPa)", "xRange": [0, 30], "yRange": [0, 320], "grid": true, "functions": [{"expr": "300*(1-exp(-0.15*x))", "label": "approach to yield-limited saturation", "color": "#dc2626"}]}
```

A 1-D thermo-mechanical layer estimate in MATLAB:

```matlab
% Estimate thermal strain and stress per layer for Ti-6Al-4V
alpha = 8.6e-6;     % 1/K, CTE
E     = 110e3;      % MPa, modulus
sy    = 900;        % MPa, yield
dT    = linspace(200, 1200, 6);     % K above stress-free temp
eps_th = alpha .* dT;               % thermal strain
sigma  = min(E .* eps_th, sy);      % clip at yield
disp([dT(:) eps_th(:) sigma(:)])
```

Mitigations: **scan-vector rotation** (e.g. 67° per layer), **base-plate
preheat** (strong in EBM), robust **supports** as heat sinks/anchors, and a
**stress-relief** cycle before removing the part from the plate.

**Next:** dimensional accuracy, tolerances and surface finish.
