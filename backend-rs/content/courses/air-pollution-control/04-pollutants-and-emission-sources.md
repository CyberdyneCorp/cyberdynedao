# Pollutants and emission sources

Air pollutants split into two families. **Primary pollutants** are
emitted directly; **secondary pollutants** form in the atmosphere from
reactions among primaries. The regulated **criteria pollutants** (the ones
with health-based ambient standards) are the core set:

- **Particulate matter (PM10, PM2.5)** - solid and liquid particles;
  PM2.5 penetrates deep into the lungs and is the largest health burden.
- **Sulfur dioxide (SO2)** - from burning sulfur-bearing fuels; drives
  acid deposition.
- **Nitrogen oxides (NOx = NO + NO2)** - from high-temperature combustion.
- **Carbon monoxide (CO)** - from incomplete combustion.
- **Ozone (O3)** - a *secondary* pollutant formed when NOx and volatile
  organic compounds react in sunlight (photochemical smog).
- **Lead (Pb)** - now largely controlled after leaded-fuel phaseouts.

Sources are categorized as **point** (a single stack), **area** (many
small diffuse sources, e.g. residential heating), **mobile** (vehicles),
and **natural** (dust, volcanoes, biogenic VOCs).

Engineers quantify emissions with **emission factors** - a mass of
pollutant per unit of activity (US EPA compiles these in AP-42):

```text
Emission rate estimate:
  E = A * EF * (1 - eta/100)

  E   = emission rate (kg/yr)
  A   = activity level (e.g. tonnes fuel burned per year)
  EF  = emission factor (kg pollutant per tonne activity)
  eta = overall control efficiency (percent)

Worked example - SO2 from fuel oil:
  A  = 5000 tonnes/yr,  EF = 18 kg SO2 per tonne (2 percent S oil)
  eta = 90 percent scrubber
  E = 5000 * 18 * (1 - 0.90) = 9000 kg SO2 per year
```

```mermaid
graph LR
    POINT["Point sources stacks"] --> AMB["Ambient air"]
    AREA["Area sources diffuse"] --> AMB
    MOBILE["Mobile sources vehicles"] --> AMB
    NAT["Natural sources"] --> AMB
    AMB --> PRIM["Primary pollutants"]
    PRIM --> SEC["Secondary ozone and smog"]
```

Remember: know the pollutant family, the source type, and the emission
factor. Together they turn "we burn fuel" into a defensible kilograms-per-
year inventory - the starting point for any control design.
