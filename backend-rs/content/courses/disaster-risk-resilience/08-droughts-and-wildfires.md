# Droughts and wildfires

**Droughts** are slow-onset disasters: a prolonged deficit of water that
creeps in over months. They come in linked stages - **meteorological**
(rainfall below normal), **agricultural** (soil moisture too low for
crops), **hydrological** (rivers and reservoirs fall), and
**socioeconomic** (water supply and economy suffer). Because they arrive
slowly and end slowly, droughts are easy to underestimate and hard to
declare over.

A common index is the **Standardized Precipitation Index (SPI)**, which
expresses rainfall as standard deviations from the local long-term mean:

```python
# Standardized Precipitation Index (simplified, normal approximation)
def spi(precip_mm, mean_mm, std_mm):
    return (precip_mm - mean_mm) / std_mm

# Example: a station whose 3-month normal is 300 mm (std 80 mm)
print(spi(140, 300, 80))   # -> -2.0  (extreme drought)

# SPI interpretation:
#   0 to -0.99   mild        -1.0 to -1.49  moderate
#  -1.5 to -1.99 severe       <= -2.0       extreme drought
```

Drought and **wildfire** are tightly coupled: drought dries the fuel, and
fire behaviour is driven by the **fire triangle** - fuel, oxygen, and
heat - amplified by weather and terrain. Fire spreads faster **uphill**
(flames preheat the slope above) and with wind and low humidity. In
Brazil the concern is acute in the Cerrado, Amazon edges, and the
Pantanal, where most ignitions are human and drought years turn them into
megafires.

Management spans **prevention** (fuel breaks, controlled/prescribed
burns, restricting ignition on high-danger days), **monitoring** (INPE
satellite hotspot detection, fire-danger indices), and **response**
(brigades and coordinated suppression).

```mermaid
graph TD
    DEFICIT["Rainfall deficit"] --> METE["Meteorological drought"]
    METE --> AGRI["Agricultural drought"]
    AGRI --> HYDRO["Hydrological drought"]
    HYDRO --> DRYFUEL["Vegetation dries out"]
    DRYFUEL --> FIRE["Wildfire ignites and spreads"]
    FIRE --> RESP["Detection and suppression"]
```

Remember: drought sets the stage and dry fuel is the ammunition - manage
water stress and fuel load early, because once a megafire runs under
drought conditions, suppression alone rarely wins.
