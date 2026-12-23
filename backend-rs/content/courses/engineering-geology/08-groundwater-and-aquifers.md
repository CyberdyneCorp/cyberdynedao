# Groundwater and aquifers

Water in the ground is central to almost every geotechnical problem: it
reduces soil strength, drives landslides, floods excavations, and attacks
foundations. Below the **water table**, the pores and fractures of the
ground are fully saturated.

Two key properties describe how ground holds and moves water:

- **Porosity** - the fraction of the volume that is void space (how much
  water it can hold).
- **Permeability** (hydraulic conductivity, k) - how easily water flows
  through it. Clean gravel is highly permeable; clay has high porosity
  but very low permeability.

A rock or soil that both stores and transmits useful water is an
**aquifer** (sand, gravel, fractured limestone). A low-permeability layer
that holds water back is an **aquitard** (clay). An **unconfined**
aquifer has the water table as its upper surface; a **confined** aquifer
is trapped between aquitards under pressure, so water in a well rises
above the aquifer top (an artesian condition).

Groundwater flow through soil follows **Darcy's law** - flow is
proportional to permeability and to the hydraulic gradient:

```text
Darcy's law:
  Q = k * i * A

  Q = flow rate (m3/s)
  k = hydraulic conductivity (m/s)
  i = hydraulic gradient = head drop / flow length (dimensionless)
  A = cross-sectional area of flow (m2)

Worked example:
  k = 1e-4 m/s (sand), head drop 2 m over 40 m length, A = 10 m2
  i = 2 / 40 = 0.05
  Q = 1e-4 * 0.05 * 10 = 5e-5 m3/s = 0.05 L/s
```

The critical engineering point is **pore water pressure**. Water in the
pores carries part of the load, reducing the **effective stress** that
holds soil grains together (Terzaghi: effective stress = total stress
minus pore pressure). Raise the pore pressure - by rain, a rising water
table, or a blocked drain - and you lower effective stress and strength.
That is the trigger behind a great many failures.

```mermaid
graph TD
    RAIN["Rainfall recharge"] --> WT["Water table"]
    WT --> UNCON["Unconfined aquifer"]
    AQT["Aquitard low permeability"] --> CONF["Confined aquifer under pressure"]
    UNCON --> FLOW["Darcy flow Q equals k i A"]
    CONF --> FLOW
    FLOW --> PWP["Pore water pressure"]
    PWP --> EFF["Lower effective stress and strength"]
```

Remember: know where the water table is and how pore pressure changes -
it is usually the difference between stable ground and failure.
