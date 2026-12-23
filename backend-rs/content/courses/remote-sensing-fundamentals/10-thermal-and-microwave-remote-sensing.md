# Thermal and microwave remote sensing

Not all remote sensing reads reflected sunlight. Two families read
different physics entirely.

**Thermal infrared** sensors measure the radiation an object **emits**
because it is warm, not what it reflects - so they work day and night. A
warmer object emits more, and at a shorter peak wavelength. Two laws
govern it:

```text
Stefan-Boltzmann (total emitted power):
  M = epsilon * sigma * T^4
    sigma   = 5.67 x 10^-8 W m^-2 K^-4
    epsilon = emissivity (0..1, how efficiently a surface radiates)
    T       = temperature in kelvin

Wien displacement (peak wavelength):
  lambda_max = b / T,   b = 2898 micrometers K
  Earth at T = 300 K -> lambda_max = 2898 / 300 = 9.66 micrometers
```

That is why thermal bands sit near 8 to 14 micrometers: it is both an
atmospheric window and where the Earth peaks. Applications include land
surface temperature, urban heat islands, wildfire detection, and
evapotranspiration. The catch: recovering true temperature requires knowing
the surface **emissivity** (water, soil and metal differ).

**Microwave** sensing uses wavelengths of centimeters. **Passive**
microwave measures naturally emitted microwaves (soil moisture, sea ice).
**Active** microwave - **radar / SAR** - sends its own pulse and times the
echo, so it needs no sunlight and, crucially, **penetrates clouds, haze and
rain**. That makes SAR the all-weather, day-or-night workhorse for flood
mapping, deformation (InSAR), and monitoring cloudy tropics. Radar responds
to surface roughness, geometry and moisture rather than color.

```mermaid
graph TD
    SRC["Energy source"] --> THERM["Thermal emitted heat"]
    SRC --> PASS["Passive microwave emitted"]
    SRC --> ACT["Active radar own pulse"]
    THERM --> TEMP["Surface temperature day and night"]
    PASS --> MOIST["Soil moisture and sea ice"]
    ACT --> ALLW["All weather cloud penetrating"]
```

Remember: thermal reads emitted heat (needs emissivity, works at night);
radar makes its own illumination and sees through clouds - both fill the
gaps that sunlit optical sensors cannot.
