# Pump-and-treat and soil vapor extraction

The first two workhorse **active** remediation methods pull contaminants out
of the ground - one from the saturated zone, one from the unsaturated zone.

**Pump-and-treat (P&T)** extracts contaminated groundwater through wells,
treats it aboveground (air stripping, granular activated carbon, advanced
oxidation), and discharges or reinjects the clean water. Its two goals are
**hydraulic containment** (the capture zone stops the plume spreading) and
**mass removal** (pulling contaminated water out). The extraction wells must
create a capture zone that fully encloses the plume:

```text
Capture-zone half-width for a single well (uniform flow, confined):
    y_max = Q / (2 * B * K * i)

    Q = pumping rate (m^3/day)   B = aquifer thickness (m)
    K = conductivity (m/day)     i = regional gradient

Worked example:
    Q = 200 m^3/day,  B = 10 m,  K = 15 m/day,  i = 0.004
    y_max = 200 / (2 * 10 * 15 * 0.004)
          = 200 / 1.2 = 167 m total capture width (2 * y_max)
If the plume is wider than this, add wells or increase Q.
```

P&T is reliable for containment but famously slow at *finishing* cleanup:
sorbed contaminant and DNAPL keep bleeding back into the water, producing a
**concentration tailing and rebound** curve. Concentrations fall fast at
first, then flatten out far above the target - often for decades.

**Soil vapor extraction (SVE)** treats the **unsaturated (vadose) zone**
above the water table. A blower applies a vacuum to wells screened in the
soil, pulling air through the pores; **volatile** contaminants (gasoline,
solvents) partition into that moving air and are drawn out for treatment.
SVE is very effective for volatile compounds in permeable soil. Adding **air
sparging** (injecting air below the water table so volatiles bubble up into
the SVE capture) extends it to the saturated zone.

```python
# Estimate SVE mass-removal rate from extracted vapor
Q_air = 500.0        # m^3/day of extracted vapor
C_vapor = 1200.0     # mg/m^3 contaminant in the vapor stream

daily_removal_g = Q_air * C_vapor / 1000.0   # mg -> g
print(f"SVE removes ~{daily_removal_g:.0f} g/day")   # ~600 g/day
# Removal declines over time as easy mass is depleted (asymptotic tailing)
```

```mermaid
graph TD
    PLUME["Groundwater plume"] --> EXW["Extraction wells pump out water"]
    EXW --> TREAT["Treatment carbon or air stripper"]
    TREAT --> DISCH["Clean water discharged or reinjected"]
    VADOSE["Vadose zone vapor"] --> SVE["SVE vacuum blower"]
    SVE --> VTREAT["Vapor treatment"]
```

Remember: P&T contains and slowly removes from the saturated zone but tails
for years; SVE strips volatiles from the vadose zone; together they are the
classic active pump-based toolkit.
