# Solid and hazardous waste treatment

Not all waste is a stream you can pipe. Solids and sludges - and the
hazardous subset that is toxic, corrosive, ignitable, or reactive - need
their own handling. Under **RCRA**, a waste is either **non-hazardous**
(managed in engineered landfills) or **hazardous** (cradle-to-grave
tracking, licensed treatment).

The main treatment routes:

- **Physical/chemical** - neutralization of acids and bases, precipitation
  of dissolved metals as hydroxides, oxidation or reduction to detoxify.
- **Stabilization and solidification** - bind contaminants (often heavy
  metals) into a solid matrix, usually cement, so they cannot leach.
- **Thermal (incineration)** - high-temperature destruction of organic
  hazardous waste; recovers energy but needs air pollution control on the
  flue gas.
- **Secure landfill** - lined, capped, and monitored disposal for residues
  that cannot be further treated.

Whether a stabilized waste is safe to landfill is decided by a **leaching
test** - the EPA **TCLP** - which simulates rainwater percolating through
the waste. A worked check on a metal-precipitation step:

```text
Metal removal by hydroxide precipitation, then a leachate check.

Influent:  C_in  = 50 mg/L dissolved lead
Effluent:  C_out = 0.5 mg/L after precipitation and filtration

Removal:  eta = (50 - 0.5) / 50 = 0.99 -> 99 percent

Leachate check (TCLP-style) on the solidified sludge:
measured leachate = 2.5 mg/L lead
regulatory limit  = 5.0 mg/L lead
2.5 < 5.0  ->  PASS, may go to a non-hazardous landfill
```

```mermaid
graph TD
    W["Waste stream"] --> CLASS["Classify hazardous or not"]
    CLASS --> PC["Physical and chemical treat"]
    PC --> STAB["Stabilize and solidify"]
    STAB --> TCLP["Leaching test TCLP"]
    TCLP --> LAND["Secure landfill if pass"]
    CLASS --> INC["Incinerate organics"]
    INC --> ASH["Treat ash and flue gas"]
```

Remember: classify first, treat to reduce toxicity and mobility, then
prove with a leaching test that what you landfill will stay put.
