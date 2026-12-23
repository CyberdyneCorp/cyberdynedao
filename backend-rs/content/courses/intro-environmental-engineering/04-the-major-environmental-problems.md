# The major environmental problems (water, air, waste, climate)

Almost everything an environmental engineer does maps to **four families
of problems**. Knowing the families - and the metrics used to measure each
- lets you place any specific task.

**Water.** Too little, too dirty, or in the wrong place. This covers
drinking-water scarcity and contamination, wastewater that pollutes rivers,
and flooding. The classic health metric for organic water pollution is
**BOD** (biochemical oxygen demand): how much dissolved oxygen microbes
consume breaking down the waste. High BOD starves fish of oxygen.

**Air.** Pollutants that harm health and ecosystems: **particulate matter
(PM2.5 and PM10)**, nitrogen oxides, sulphur dioxide, ozone and carbon
monoxide. PM2.5 - fine particles that reach deep into the lungs - is the
single largest environmental health risk worldwide.

**Waste.** The solids and hazardous materials society discards:
municipal solid waste, industrial and hazardous waste, and now electronic
waste. The strategy is the **waste hierarchy** (prevent, reuse, recycle,
recover, then dispose) rather than defaulting to landfill.

**Climate.** Greenhouse gases - mainly carbon dioxide, methane and nitrous
oxide - trapping heat and destabilising the climate. Measured in **carbon
dioxide equivalent** so gases of different potency can be summed.

These families interlock: a landfill leaks into water and emits methane
(climate); burning waste affects air. The engineer works across the web,
not one silo.

```mermaid
graph TD
    ENV["Environmental problems"] --> WATER["Water scarcity and pollution"]
    ENV --> AIR["Air pollution PM and gases"]
    ENV --> WASTE["Solid and hazardous waste"]
    ENV --> CLIMATE["Greenhouse gas emissions"]
    WASTE --> WATER
    WASTE --> CLIMATE
```

A few reference thresholds an engineer keeps in mind:

```text
Indicative health and quality guidelines
  WHO PM2.5 annual guideline        : 5 ug/m3
  WHO drinking water, E. coli       : 0 per 100 mL
  Well-treated sewage effluent BOD  : < 20 mg/L (varies by regulation)
  Global warming potential, methane : ~28 x CO2 over 100 years
```

Remember: water, air, waste and climate - four families, each with its own
yardstick, all connected. Most of the field is some combination of these.
