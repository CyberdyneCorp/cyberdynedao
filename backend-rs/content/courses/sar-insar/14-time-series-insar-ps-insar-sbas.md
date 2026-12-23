# Time-series InSAR (PS-InSAR, SBAS)

A single interferogram is corrupted by **atmosphere** (water vapour delay
changes each date) and by **decorrelation**. To measure slow motion (a few
mm/year) reliably you process a **stack** of many acquisitions over years
and exploit the fact that atmosphere is random in time while deformation
is steady. Two complementary methods lead.

**Persistent Scatterer InSAR (PS-InSAR)** finds individual pixels - rocks,
rooftops, poles, corner reflectors - whose scattering stays **coherent
over the whole stack**. On those persistent scatterers the phase is
clean, so you fit a temporal model (linear velocity plus topographic error
plus atmospheric phase screen) and solve for millimetre-per-year rates.
PS points are dense in cities, sparse in fields.

**Small Baseline Subset (SBAS)** instead forms many interferograms among
image pairs with **small temporal and perpendicular baselines** (to
maximize coherence), then inverts the network for a consistent
displacement time series - typically after multilooking, so it favours
**distributed scatterers** (fields, deserts) rather than single points.

```text
Select PS candidates by amplitude stability:
  D_A = sigma_amplitude / mean_amplitude     (dispersion index)
  keep pixels with D_A < 0.25  as persistent scatterer candidates.

Fit per-PS temporal model over dates t_k:
  phi(t_k) = (4*pi/lambda) * v * t_k  +  phi_topo(B_perp,k)  +  phi_atmos,k
  solve for velocity v and residual height; APS separated by
  spatial-low / temporal-high filtering across the stack.
```

Both build a **deformation velocity map** plus a **time series** per point.
The atmospheric phase screen (APS) is estimated as spatially smooth but
temporally uncorrelated and removed - the key that turns noisy single
interferograms into millimetre trends.

```mermaid
graph TD
    STACK["Stack of many SLCs"] --> PS["PS select stable pixels"]
    STACK --> SB["SBAS small baseline pairs"]
    PS --> MODEL["Fit velocity plus topo error"]
    SB --> INV["Invert network for time series"]
    MODEL --> APS["Estimate and remove atmosphere"]
    INV --> APS
    APS --> VEL["Velocity map mm per year"]
    VEL --> TS["Per point displacement time series"]
```

Remember: single interferograms are noisy; stacking many dates and
separating steady deformation from random atmosphere - via persistent
points (PS) or small-baseline networks (SBAS) - yields mm/year velocities.
