# Carbon and water footprints

A **footprint** applies life-cycle thinking to a single impact category to
give one comparable number. Two matter most in practice.

The **carbon footprint** is the total greenhouse-gas emissions of a
product, activity or person, expressed in **CO2e** over the life cycle. It
is a single-issue LCA (the global-warming category) and is standardized
for products by **ISO 14067** and **PAS 2050**. Aggregate gases with GWP:

```text
Carbon footprint = sum over gases of ( mass_gas x GWP_gas )

Example - a meal with mixed emissions:
  CO2 : 2.0 kg   x  1    =  2.0 kg CO2e
  CH4 : 0.05 kg  x  28   =  1.4 kg CO2e
  N2O : 0.004 kg x  265  =  1.06 kg CO2e
  -------------------------------------
  Total footprint        =  4.46 kg CO2e
```

The **water footprint** (Hoekstra, standardized in **ISO 14046**) is the
volume of freshwater consumed and polluted across the life cycle, split
into three colours:

- **Blue water** - surface and groundwater consumed (irrigation, process).
- **Green water** - rainwater stored in soil and used by crops.
- **Grey water** - the freshwater needed to **dilute pollution** back to
  standards.

```text
Grey water footprint (dilution volume):

  Grey = L / (c_max - c_nat)

  L      = pollutant load released        (kg/year)
  c_max  = ambient water-quality limit    (kg/m3)
  c_nat  = natural background concentration (kg/m3)

Example - 1000 kg/yr of nitrate, limit 0.010 kg/m3, background 0.001:
  Grey = 1000 / (0.010 - 0.001) = 1000 / 0.009 = about 111000 m3/yr
```

Footprints turn diffuse impacts into a decision number - "this shirt is
2.1 kg CO2e and 2700 litres of water" - but a number is only as honest as
its **boundary and functional unit**, so those must travel with it.

```mermaid
graph TD
    LC["Product life cycle"] --> GAS["Greenhouse gas emissions"]
    LC --> H2O["Freshwater use and pollution"]
    GAS --> CF["Carbon footprint in CO2e"]
    H2O --> BLUE["Blue water consumed"]
    H2O --> GREEN["Green rainwater used"]
    H2O --> GREY["Grey dilution water"]
    BLUE --> WF["Water footprint total"]
    GREEN --> WF
    GREY --> WF
```

Remember: a footprint is a single-issue life-cycle number - carbon in
CO2e via GWP, water as blue plus green plus grey - and it only means
something with its boundary stated.
