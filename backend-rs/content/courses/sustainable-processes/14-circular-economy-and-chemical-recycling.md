# Circular economy and chemical recycling

The linear model - **take, make, dispose** - dumps the carbon and value in
products into landfill or incineration. The **circular economy** keeps
materials in use: reduce, reuse, and recycle carbon back into feedstock. For
plastics, the frontier is **chemical recycling**, which complements
mechanical recycling.

- **Mechanical recycling** - grind, melt, and re-mould. Cheap and low-energy,
  but each cycle **degrades** the polymer chains, and mixed or contaminated
  streams are hard to handle. Quality declines - "downcycling."
- **Chemical (advanced) recycling** - break the polymer back down to
  **monomers or feedstock molecules**, then re-polymerize to **virgin-grade**
  material. It handles mixed and dirty streams and closes the loop truly.

Chemical recycling routes:

- **Depolymerization (solvolysis)** - reverse the polymerization chemistry.
  **Glycolysis of PET** cleaves the ester bonds back to the BHET monomer -
  works because PET is a condensation polymer with cleavable linkages.
- **Pyrolysis** - heat mixed plastics without oxygen to a **pyrolysis oil**
  that a steam cracker can use as naphtha substitute. Handles polyolefins
  (PE, PP) that resist solvolysis.
- **Gasification** - to syngas for methanol or synthesis.

A simple **mass-balance** shows why yield and energy matter:

```text
Pyrolysis plant carbon balance (per 100 kg mixed plastic waste):
    Feed carbon:      ~85 kg C
    Pyrolysis oil:    60 kg  (the valuable naphtha substitute)
    Gas (fuel, burned on site): 25 kg
    Char and losses:  15 kg

    Circular carbon efficiency = oil to cracker / feed
                               = 60 / 100 = 60%
    Energy check: the 25 kg of gas often fuels the process,
    so the net electricity or heat import sets the CO2 footprint.
```

The strategy hierarchy is the **waste hierarchy**: prevention and reuse beat
recycling, and all beat energy recovery (incineration) or disposal. Chemical
recycling is not a licence to make more single-use plastic; it is the last
loop-closing step for what cannot be reduced or reused.

```mermaid
graph TD
    WASTE["Mixed plastic waste"] --> SORT["Sort and clean"]
    SORT --> MECH["Mechanical recycling"]
    SORT --> CHEM["Chemical recycling"]
    CHEM --> DEPOLY["Depolymerization to monomer"]
    CHEM --> PYRO["Pyrolysis to feedstock oil"]
    DEPOLY --> VIRGIN["Virgin grade polymer"]
    PYRO --> CRACK["Back to steam cracker"]
```

Remember: mechanical recycling is cheap but downcycles; **chemical recycling
returns plastic to monomers or feedstock** for virgin-grade loops - but it
sits *below* reduce and reuse in the waste hierarchy.
