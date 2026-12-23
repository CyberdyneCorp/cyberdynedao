# Sedimentation and flotation

After flocculation you have big, heavy flocs suspended in the water. Now
you separate them. The two main approaches are **sedimentation** (let them
sink) and **dissolved air flotation** (float them up).

**Sedimentation** is gravity settling in a large, quiet basin. The
governing design parameter is the **surface overflow rate (SOR)**, also
called the **surface loading rate** - the flow divided by the basin's
horizontal surface area. A particle is captured if its settling velocity is
at least the overflow rate:

```text
Surface overflow rate:
  SOR = Q / A          [m3/(m2.day)]  = m/day
    Q = flow [m3/day]
    A = plan surface area [m2]
  A particle settles out if v_settle >= SOR.

Typical SOR for floc after coagulation: 20 to 40 m3/(m2.day)

Worked example (sizing a settling basin):
  Q = 208 L/s = 208 * 86.4 = 17,971 m3/day
  Choose SOR = 30 m3/(m2.day)
  A = Q / SOR = 17,971 / 30 = 599 m2
  (e.g. a basin about 12 m wide x 50 m long)

Detention time also matters:
  t = V / Q  ->  aim for roughly 2 to 4 hours
```

Notice the SOR depends on **area, not depth** - a classic result of ideal
settling theory. **High-rate settlers** exploit this by adding inclined
**plates or tubes** that multiply the effective settling area in the same
footprint.

**Dissolved air flotation (DAF)** is the alternative for water with *light*
flocs that settle poorly - algae-laden or low-turbidity, highly coloured
water. Air is dissolved into recycled water under pressure, then released;
the resulting **microbubbles** attach to flocs and carry them to the
surface as a float layer skimmed off the top. DAF is compact and fast.

```mermaid
graph TD
    IN["Flocculated water"] --> CHOICE{"Floc density"}
    CHOICE -->|"heavy floc"| SED["Sedimentation gravity settling"]
    CHOICE -->|"light floc or algae"| DAF["Dissolved air flotation"]
    SED --> CLAR["Clarified water to filters"]
    DAF --> CLAR
    SED --> SLUDGE["Settled sludge"]
    DAF --> FLOAT["Skimmed float"]
```

Remember: sedimentation is sized by surface overflow rate (area, not
depth); DAF floats light flocs that will not sink. Both hand clarified
water to the filters.
