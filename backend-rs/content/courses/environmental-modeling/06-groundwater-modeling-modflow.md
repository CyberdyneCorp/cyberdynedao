# Groundwater modeling (MODFLOW)

Groundwater flow is governed by **Darcy's law**: flow through porous media
is proportional to the **hydraulic conductivity** and the **hydraulic
gradient**. Combine Darcy's law with a mass balance on a control volume and
you get the **groundwater flow equation** that every aquifer model solves.

```text
Darcy's law:   q = -K * dh/dx        (specific discharge, or Darcy flux)
  K    = hydraulic conductivity (m/d)
  dh/dx= hydraulic gradient (head drop per distance)
Actual seepage velocity:  v = q / n_e   (n_e = effective porosity)

Governing flow equation (transient, confined):
  d/dx(Kx dh/dx) + d/dy(Ky dh/dy) + d/dz(Kz dh/dz) + W = Ss dh/dt
  W  = source/sink (recharge, wells)
  Ss = specific storage
```

Analytical solutions exist only for simple geometry, so real aquifers are
solved **numerically**. The industry standard is **MODFLOW** (US
Geological Survey), a **finite-difference** code: the aquifer is divided
into a grid of cells; MODFLOW writes the flow equation for each cell and
solves the linked system for the **head** in every cell. Wells, rivers,
recharge, and boundaries are added as **packages**.

A quick Darcy calculation shows the scale of movement:

```python
K = 10.0       # hydraulic conductivity, m/d
dh = 2.0       # head drop, m
L = 500.0      # flow path length, m
n_e = 0.25     # effective porosity

q = K * (dh / L)          # Darcy flux = 0.04 m/d
v = q / n_e               # seepage velocity = 0.16 m/d
travel_time = L / v       # ~3125 days ~= 8.6 years
print(round(q, 3), round(v, 3), round(travel_time))
```

Groundwater moves slowly - which is exactly why contamination is so
persistent and why predictive models matter for wellhead protection and
plume capture. Contaminant transport (advection plus dispersion plus
reaction) is then solved on the same grid by companions like **MT3D**.

```mermaid
graph TD
    HEAD["Hydraulic head field"] --> DARCY["Darcy flux q equals minus K grad h"]
    DARCY --> GRID["Finite difference grid of cells"]
    GRID --> SOLVE["Solve head in every cell"]
    RECH["Recharge and wells"] --> GRID
    BND["Boundary conditions"] --> GRID
    SOLVE --> TRANS["Transport of contaminants"]
```

Remember: Darcy's law plus a cell-by-cell mass balance is what MODFLOW
solves; heads give you fluxes, fluxes give you velocities, and velocities
tell you how fast a plume travels.
