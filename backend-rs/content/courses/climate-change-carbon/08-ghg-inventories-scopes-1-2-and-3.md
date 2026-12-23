# GHG inventories (scopes 1, 2 and 3)

Before you can cut emissions you must **measure** them. A **greenhouse-gas
inventory** is an organization's accounting of the emissions it causes,
compiled under the **GHG Protocol** (and formalized in **ISO 14064-1**).
Emissions are sorted into three **scopes** to avoid double-counting and to
show where an organization has direct versus indirect influence:

- **Scope 1 - direct** emissions from sources the company owns or
  controls: fuel burned in boilers, furnaces and company vehicles,
  process emissions, refrigerant leaks.
- **Scope 2 - indirect from purchased energy**: the emissions from
  generating the electricity, steam, heat or cooling the company buys.
- **Scope 3 - all other indirect** emissions across the value chain:
  purchased goods and services, business travel, employee commuting,
  transport and distribution, use of sold products, end-of-life. Usually
  the **largest** and hardest to measure - often 70 percent or more of
  the total.

The core calculation everywhere is **activity data multiplied by an
emission factor**:

```text
Emissions (kg CO2e) = Activity data x Emission factor

Example - Scope 1, natural gas in a boiler:
  Activity data     = 100000 kWh of natural gas burned
  Emission factor   = 0.184 kg CO2e per kWh   (national fuel factor)
  Emissions         = 100000 x 0.184 = 18400 kg CO2e = 18.4 t CO2e

Example - Scope 2, purchased electricity (location-based):
  Activity data     = 250000 kWh from the grid
  Grid factor       = 0.075 kg CO2e per kWh   (low-carbon grid)
  Emissions         = 250000 x 0.075 = 18750 kg CO2e = 18.75 t CO2e
```

Scope 2 has two accounting methods: **location-based** (the average grid
factor where you operate) and **market-based** (reflecting the specific
electricity contracts or renewable certificates you purchase). Best
practice reports **both**.

```mermaid
graph TD
    SRC["Company activities"] --> S1["Scope 1 direct fuel and process"]
    SRC --> S2["Scope 2 purchased electricity and heat"]
    SRC --> S3["Scope 3 value chain up and downstream"]
    S1 --> INV["GHG inventory in CO2e"]
    S2 --> INV
    S3 --> INV
    INV --> REPORT["Report and set targets"]
```

Remember: activity data times emission factor, sorted into three scopes.
Scope 3 is usually the biggest and the reason a credible target must look
beyond a company's own fences.
