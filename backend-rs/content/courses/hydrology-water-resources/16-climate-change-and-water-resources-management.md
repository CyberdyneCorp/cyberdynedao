# Climate change and water resources management

Classical hydrology assumes **stationarity** - that the statistics of the
past predict the future. A warming climate breaks that assumption: warmer
air holds more moisture (about 7 percent more per degree C, the
**Clausius-Clapeyron** relation), which intensifies extreme rainfall,
shifts snowmelt earlier, and lengthens droughts. The famous phrase is
**"stationarity is dead"** - the historical record alone no longer sizes
infrastructure safely.

What changes for the water engineer:

- **More intense design storms.** IDF curves built on old records
  **underestimate** future extremes; agencies now publish climate-adjusted
  IDF curves and apply **change factors** to design intensities.
- **Shifted timing and supply.** Earlier snowmelt and longer dry spells
  stress reservoir operation, irrigation, and water supply reliability.
- **Deeper uncertainty.** Design now spans a **range** of climate
  scenarios rather than one stationary record.

The management response is **resilience and adaptation** across the whole
cycle:

- **Green infrastructure and low-impact development (LID)** - rain
  gardens, permeable pavement, bioswales, detention ponds. They restore
  infiltration, so a higher CN basin behaves more like a lower one.
- **Integrated water resources management (IWRM)** - manage supply,
  demand, flood, and ecology together at the basin scale, not structure
  by structure.
- **Digital tools** - real-time IoT gauges, remote sensing, and
  ML-based streamflow and flood forecasting turn static design into
  adaptive, data-driven operation; **digital twins** of a basin test
  scenarios before they happen.

```mermaid
graph TD
    WARM["Warming climate"] --> MOIST["More atmospheric moisture"]
    MOIST --> EXTREME["More intense storms"]
    WARM --> TIMING["Earlier snowmelt and droughts"]
    EXTREME --> NONSTAT["Stationarity no longer holds"]
    TIMING --> NONSTAT
    NONSTAT --> ADAPT["Adaptive design"]
    ADAPT --> GREEN["Green infrastructure and LID"]
    ADAPT --> IWRM["Integrated basin management"]
    ADAPT --> DIGITAL["Sensors and forecasting"]
```

**Worked example - a climate change factor on design intensity.** A
region projects a 15 percent increase in extreme rainfall intensity by
end of century. A culvert now sized for i = 90 mm/hr should be checked
against:

```text
Adjusted intensity:
  i_future = i * (1 + change factor)
           = 90 * (1 + 0.15)
           = 90 * 1.15  =  103.5 mm/hr

Using the rational method (Q proportional to i), the design peak flow
rises by the same 15 percent. A culvert sized only for today's 90 mm/hr
would be under-capacity for the projected storm - so engineers add
freeboard, upsize, or add green infrastructure to absorb the difference.
```

Remember: the historical record is necessary but no longer sufficient.
Design for a range of futures, restore natural infiltration and storage,
and manage the whole basin adaptively - resilience, not a single
stationary number, is the goal.
