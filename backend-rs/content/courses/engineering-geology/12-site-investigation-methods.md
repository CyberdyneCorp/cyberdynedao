# Site investigation methods

You cannot design safely for ground you have not investigated. A **site
investigation (SI)** builds a picture of the subsurface - the ground
model - before design. It has direct and indirect methods, and good
practice combines them.

The staged approach:

- **Desk study and walkover** - existing geological maps, air photos,
  historical records, and a site visit. Cheap, and it targets everything
  that follows.
- **Boreholes** - the direct backbone of SI: drilling to bring up soil
  and rock **samples** and to install instruments. Samples let you
  classify and lab-test the ground; the borehole log records the
  sequence with depth.
- **In-situ tests** - measurements in the ground itself. The **Standard
  Penetration Test (SPT)** counts the blows N to drive a sampler 300 mm
  and indexes soil density; the **Cone Penetration Test (CPT)** pushes
  an instrumented cone for a continuous strength profile.
- **Geophysics** - indirect, non-intrusive imaging between boreholes:
  **seismic refraction** (wave speed rises with rock quality and depth
  to bedrock), **electrical resistivity** (maps clay, water and
  cavities). It is fast and areal but must be **calibrated** against
  boreholes - it infers, it does not sample.

For rock cores, the key quality index is the **Rock Quality Designation
(RQD)**:

```text
Rock Quality Designation (RQD):
  RQD = (sum of intact core pieces >= 100 mm) / (total core run) * 100

Example: a 2.0 m core run; sound pieces >= 100 mm total 1.5 m
  RQD = 1.5 / 2.0 * 100 = 75 %   ->  "Fair" rock

  RQD classes:  0-25 Very poor | 25-50 Poor | 50-75 Fair
                75-90 Good     | 90-100 Excellent
```

Boreholes give hard truth at points; geophysics interpolates cheaply
between them. Combine them so the ground model is both accurate and
continuous - and always investigate deep enough to cover the zone your
structure will stress.

```mermaid
graph TD
    DESK["Desk study and walkover"] --> PLAN["Investigation plan"]
    PLAN --> BH["Boreholes and sampling"]
    PLAN --> INSITU["In situ tests SPT and CPT"]
    PLAN --> GEO["Geophysics seismic and resistivity"]
    BH --> MODEL["Ground model"]
    INSITU --> MODEL
    GEO --> CAL["Calibrate against boreholes"]
    CAL --> MODEL
    MODEL --> DESIGN["Input to design"]
```

Remember: boreholes sample the truth at points, geophysics fills the gaps
between them - use both, calibrate one against the other, and build a
ground model before you design.
