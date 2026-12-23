# Compaction (Proctor)

**Compaction** is the *mechanical* densification of soil by expelling
**air** from the voids - not water. Denser soil means higher strength,
lower permeability and less future settlement, so nearly every
embankment, road subgrade and earth dam is compacted and controlled.

The reference test is the **Proctor test** (ABNT NBR 7182; standard and
modified energies). Soil is compacted in a mould at several water contents,
and for each we compute the **dry unit weight**:

```text
Dry unit weight   gamma_d = gamma / (1 + w)

  gamma = bulk (moist) unit weight = W / V
  w     = water content (decimal)
```

Plot gamma_d against w and you get the **compaction curve**, a hump:

- Too dry: grains resist rearrangement, low density.
- Adding water lubricates the grains, density rises to a **peak**.
- Past the peak, water starts filling voids that soil should occupy,
  pushing grains apart, and density falls.

The peak defines two design targets:

```text
Maximum dry unit weight   gamma_d,max   (top of the curve)
Optimum moisture content  OMC = w at the peak

Above the curve is the "zero air voids" line (S = 1):
   gamma_d,zav = (Gs * gamma_w) / (1 + w * Gs)
No real compaction curve can cross it - you cannot remove all air.
```

Field control compares the site to the lab peak using **relative
compaction**:

```text
Relative compaction  RC = gamma_d,field / gamma_d,max  * 100 percent
Typical spec:  RC >= 95 percent  of the modified Proctor maximum,
               placed near OMC.

Worked example:  gamma_d,max = 18.5 kN/m3,  field gamma_d = 17.8 kN/m3
RC = 17.8 / 18.5 * 100 = 96.2 percent   ->  passes a 95 percent spec.
```

```mermaid
graph TD
    TEST["Proctor test"] --> POINTS["Compact at several water contents"]
    POINTS --> GD["Compute dry unit weight each point"]
    GD --> CURVE["Plot compaction curve"]
    CURVE --> PEAK["Peak gives gamma d max and OMC"]
    PEAK --> FIELD["Field control"]
    FIELD --> RC["Relative compaction versus spec"]
```

Remember: compaction removes air, not water; the Proctor peak sets the
target dry density and the optimum moisture, and the field is checked
against it with relative compaction.
