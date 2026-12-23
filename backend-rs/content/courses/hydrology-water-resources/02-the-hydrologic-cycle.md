# The hydrologic cycle

The **hydrologic cycle** is the continuous circulation of water through
the atmosphere, land, and oceans, driven by solar energy and gravity.
Water **evaporates** from oceans and soil, **transpires** from plants,
condenses into clouds, falls as **precipitation**, and returns to the sea
as **surface runoff** and **groundwater flow**. No water is created or
destroyed - it is only stored and moved between reservoirs.

The engineering tool that captures this is the **water balance**. Over a
watershed and a time period, what comes in must equal what leaves plus
the change in storage:

- **P** = precipitation (in)
- **Q** = runoff / streamflow out (out)
- **ET** = evapotranspiration (out)
- **G** = net groundwater exchange (out or in)
- **dS** = change in storage (soil moisture, snowpack, reservoirs)

```mermaid
graph LR
    OCEAN["Ocean and soil"] --> EVAP["Evaporation"]
    PLANTS["Vegetation"] --> TRANS["Transpiration"]
    EVAP --> CLOUD["Condensation"]
    TRANS --> CLOUD
    CLOUD --> PRECIP["Precipitation"]
    PRECIP --> RUNOFF["Surface runoff"]
    PRECIP --> INFIL["Infiltration"]
    RUNOFF --> OCEAN
    INFIL --> GW["Groundwater to ocean"]
```

**Worked example - annual water balance of a basin.** A 50 km2 catchment
receives 1200 mm of rain in a year. Streamflow at the outlet totals
480 mm depth, and evapotranspiration is estimated at 650 mm. What is the
change in storage?

```text
Water balance:  dS = P - Q - ET
  dS = 1200 - 480 - 650  =  70 mm

Interpretation: +70 mm of water was ADDED to storage this year
(recharged soil moisture and aquifers). A negative dS would mean the
basin drew DOWN its stored water - a drought signal.

Runoff coefficient (fraction of rain that became streamflow):
  C = Q / P = 480 / 1200 = 0.40  (40 percent)
```

Remember: the water balance is bookkeeping for a watershed. Every
hydrologic design - reservoir yield, drought reserve, recharge estimate -
starts by deciding which term you are solving for.
