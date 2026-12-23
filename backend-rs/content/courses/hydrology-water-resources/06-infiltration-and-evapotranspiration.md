# Infiltration and evapotranspiration

Not all rain becomes runoff. Two **losses** intercept it first:
**infiltration** (water soaking into the soil) and **evapotranspiration**
(water returning to the atmosphere). Runoff is what is left over, so
estimating these losses is central to any runoff prediction.

**Infiltration** is highest when the soil is dry and decays toward a
steady rate as the soil saturates. The classic model is **Horton's
equation**, an exponential decay from an initial capacity to a final
capacity:

```text
Horton infiltration capacity:
  f(t) = fc + (f0 - fc) * e^(-k t)

  f0 = initial capacity (mm/hr, dry soil)
  fc = final steady capacity (mm/hr, saturated)
  k  = decay constant (1/hr)

Example: f0 = 30 mm/hr, fc = 6 mm/hr, k = 2 /hr, at t = 1 hr:
  f(1) = 6 + (30 - 6) * e^(-2*1)
       = 6 + 24 * 0.135
       = 6 + 3.25  =  9.25 mm/hr
So after one hour the soil accepts only about 9 mm/hr; rain above that
rate ponds and becomes runoff.
```

**Evapotranspiration (ET)** combines direct **evaporation** from soil and
water surfaces with **transpiration** from plants. **Potential ET (PET)**
is the demand if water were unlimited; **actual ET** is limited by how
much water is available. ET is estimated from climate data (temperature,
radiation, humidity, wind) using methods such as **Penman-Monteith**
(the standard) or the simpler temperature-based **Thornthwaite** and
**Blaney-Criddle**.

```mermaid
graph TD
    RAIN["Rainfall on the surface"] --> INTER["Interception by plants"]
    RAIN --> INFIL["Infiltration into soil"]
    RAIN --> PONDING["Rain above infiltration rate"]
    INFIL --> SOIL["Soil moisture storage"]
    SOIL --> ET["Evapotranspiration back to air"]
    SOIL --> RECHARGE["Deep percolation to aquifer"]
    PONDING --> RUNOFF["Surface runoff"]
```

Why it matters: a **crop water requirement** for irrigation is basically
actual ET minus effective rainfall. A **flood estimate** is total rain
minus infiltration and other losses. The same two loss processes drive
both water supply and flood design - just with opposite emphasis.

Remember: rainfall minus losses equals runoff. Infiltration governs the
fast, storm-scale loss; evapotranspiration governs the slow, seasonal
loss. Get the losses right and the runoff falls out.
