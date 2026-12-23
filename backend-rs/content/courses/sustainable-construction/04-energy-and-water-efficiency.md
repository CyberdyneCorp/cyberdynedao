# Energy and water efficiency

Operational carbon is driven by how much **energy and water** an asset
consumes in use. The cheapest, cleanest unit is the one you never need, so
efficiency starts with **passive design** before any equipment is sized.

**Passive strategies** (little or no running energy):

- **Orientation and shading** - control solar gain; overhangs sized for the
  sun path cut cooling load.
- **Envelope** - insulation, airtightness, and thermal mass reduce heating
  and cooling demand.
- **Daylight and natural ventilation** - displace electric lighting and
  mechanical cooling where climate allows.

Then **active efficiency**: high-efficiency HVAC, LED lighting, heat
recovery, variable-speed drives, and controls. The headline metric is
**Energy Use Intensity (EUI)** - annual energy per unit floor area, in
kWh per square metre per year. Lower is better, and it lets you benchmark
very different buildings on one number.

Water follows the same logic. **Water efficiency** combines low-flow
fixtures, leak detection, rainwater harvesting, and greywater reuse. In
data centres and industry the analogous ratio is **Water Use Efficiency
(WUE)**.

```mermaid
graph LR
    DEMAND["Reduce demand"] --> PASSIVE["Passive design"]
    PASSIVE --> ACTIVE["Efficient systems"]
    ACTIVE --> METER["Meter and benchmark"]
    METER --> EUI["Energy use intensity"]
    METER --> WUE["Water use intensity"]
    EUI --> IMPROVE["Target and improve"]
    WUE --> IMPROVE
```

A worked **EUI** and operational-carbon estimate for an office:

```text
Given:
  Gross floor area          = 5,000 m2
  Annual electricity        = 450,000 kWh
  Annual gas (heating)      = 300,000 kWh
  Grid emission factor      = 0.20 kg CO2 / kWh
  Gas emission factor       = 0.18 kg CO2 / kWh

EUI = total energy / floor area
    = (450,000 + 300,000) kWh / 5,000 m2
    = 150 kWh / m2 / yr

Operational carbon (per year):
  Electricity = 450,000 x 0.20 = 90,000 kg CO2
  Gas         = 300,000 x 0.18 = 54,000 kg CO2
  Total       = 144,000 kg CO2 = 144 t CO2 / yr

Carbon intensity = 144,000 / 5,000 = 28.8 kg CO2 / m2 / yr
```

Remember: reduce demand with passive design first, make what remains
efficient, and manage by metering - you cannot improve what you do not
measure.
