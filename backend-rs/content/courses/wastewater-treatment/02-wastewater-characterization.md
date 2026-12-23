# Wastewater characterization

Before you can treat wastewater you must **quantify** it. Two things
matter: the **flow** (how much, and how it varies over the day) and the
**concentration** of each contaminant. Multiply them and you get the
**load** - the mass of pollutant arriving per day, which is what governs
reactor sizing.

The key quality parameters:

- **BOD (Biochemical Oxygen Demand)** - the oxygen microbes consume to
  degrade the **biodegradable** organic matter. Typical raw domestic
  sewage is around 250 to 400 mg/L.
- **COD (Chemical Oxygen Demand)** - oxygen to chemically oxidize
  **all** organic matter. Always higher than BOD; the **COD/BOD ratio**
  tells you how biodegradable the effluent is (near 2 for domestic,
  much higher for many industrial wastes).
- **TSS (Total Suspended Solids)** - the particulate fraction removed by
  settling and filtration.
- **Nitrogen and phosphorus** - nutrients that cause **eutrophication**.
- **Coliforms** - indicator organisms for pathogen risk.

**Per capita contributions** let you estimate loads from population: in
Brazil a common value is about **54 g BOD per person per day** and roughly
**150 to 200 L of water per person per day**.

```text
Design example - load from a town of 20,000 people

Flow:  Q = 20,000 people x 160 L/person/day
         = 3,200,000 L/day = 3,200 m3/day

BOD load: L = 20,000 people x 54 g BOD/person/day
            = 1,080,000 g/day = 1,080 kg BOD/day

Check concentration:
  C = load / flow = 1,080 kg/day / 3,200 m3/day
    = 0.3375 kg/m3 = 337.5 mg/L   (typical domestic sewage)
```

```mermaid
graph LR
    FLOW["Flow in cubic meters per day"] --> LOAD["Pollutant load in kg per day"]
    CONC["Concentration in mg per L"] --> LOAD
    LOAD --> SIZE["Reactor and unit sizing"]
    POP["Population and per capita rates"] --> FLOW
    POP --> CONC
```

Remember: **load equals flow times concentration**. Get the
characterization right and every downstream design follows; get it wrong
and the plant is under or over built.
