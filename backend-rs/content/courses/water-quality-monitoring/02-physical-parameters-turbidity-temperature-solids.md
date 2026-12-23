# Physical parameters - turbidity, temperature, solids

The **physical parameters** describe water without chemistry - how clear,
how warm, and how much suspended and dissolved matter it carries. They are
fast, cheap, and often the first sign something has changed.

**Turbidity** is the cloudiness caused by suspended particles scattering
light, measured by a nephelometer in **NTU** (Nephelometric Turbidity
Units). High turbidity shelters pathogens from disinfection and signals
erosion or a discharge. WHO recommends drinking water below **1 NTU** for
effective disinfection; CONAMA 357 sets limits by water class.

**Temperature** controls almost everything else: it sets the maximum
**dissolved oxygen** the water can hold (warmer water holds less), speeds
up reactions and biological demand, and shifts species. A thermal
discharge that raises temperature can suffocate a healthy stream.

**Solids** are split by how you separate them. Filter a known volume,
dry, and weigh:

- **Total Suspended Solids (TSS)** - retained on the filter.
- **Total Dissolved Solids (TDS)** - pass through, left after evaporation.
- **Total Solids (TS)** = TSS + TDS.

The gravimetric formula for suspended solids:

```text
TSS (mg/L) = (A - B) * 1000 / V

  A = mass of filter + dried residue (mg)
  B = mass of clean filter (mg)
  V = sample volume filtered (mL)

Worked example:
  clean filter B      = 1500.0 mg
  filter + residue A  = 1512.5 mg
  volume V            = 250 mL
  TSS = (1512.5 - 1500.0) * 1000 / 250
      = 12.5 * 1000 / 250
      = 50 mg/L
```

```mermaid
graph TD
    SAMPLE["Water sample"] --> FILTER["Filter known volume"]
    FILTER --> RETAINED["Retained on filter is TSS"]
    FILTER --> THROUGH["Passes through"]
    THROUGH --> EVAP["Evaporate and dry"]
    EVAP --> TDS["Residue is TDS"]
    RETAINED --> TOTAL["TS equals TSS plus TDS"]
    TDS --> TOTAL
```

Remember: physical parameters are the quick screen - turbidity for
clarity, temperature because it governs oxygen and rates, solids for the
load the water carries.
