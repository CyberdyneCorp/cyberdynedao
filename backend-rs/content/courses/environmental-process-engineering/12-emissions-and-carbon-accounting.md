# Emissions and carbon accounting

You cannot manage what you do not measure. **Carbon accounting** quantifies
a facility's or product's **greenhouse gas** emissions in a common
currency: **CO2 equivalents (CO2e)**, which weights each gas by its
**global warming potential (GWP)**. Methane's 100-year GWP is about 28, so
1 tonne of methane counts as roughly 28 tonnes of CO2e.

The **GHG Protocol** sorts emissions into three **scopes**:

- **Scope 1** - direct emissions from sources you own or control (furnaces,
  process reactions, company vehicles).
- **Scope 2** - indirect emissions from the energy you purchase
  (electricity, steam).
- **Scope 3** - everything else in the value chain (purchased goods,
  transport, product use and disposal). Usually the largest and hardest.

Most emissions are estimated with an **emission factor** - activity data
times an emissions-per-unit figure:

```text
Emissions = Activity data * Emission factor

Scope 1 - natural gas combustion:
fuel burned      = 500000 m3 natural gas
emission factor  = 1.9 kg CO2 per m3
Scope 1 = 500000 * 1.9 = 950000 kg = 950 t CO2

Scope 2 - purchased electricity:
electricity      = 2000 MWh
grid factor      = 0.4 t CO2e per MWh
Scope 2 = 2000 * 0.4 = 800 t CO2e

Convert a methane leak to CO2e (GWP = 28):
10 t CH4 * 28 = 280 t CO2e
```

```mermaid
graph TD
    ACT["Activity data"] --> EF["Emission factor"]
    EF --> CO2E["Emissions in CO2e"]
    S1["Scope 1 direct"] --> CO2E
    S2["Scope 2 purchased energy"] --> CO2E
    S3["Scope 3 value chain"] --> CO2E
    CO2E --> REPORT["Inventory and reduction targets"]
```

Remember: convert everything to CO2e with GWPs, split emissions into the
three scopes, and estimate each with activity data times an emission
factor. That inventory is the baseline every reduction target measures against.
