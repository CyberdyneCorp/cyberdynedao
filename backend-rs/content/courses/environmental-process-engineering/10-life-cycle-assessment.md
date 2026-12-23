# Life-cycle assessment

Cleaning one pipe can be an illusion if it just moves the burden
elsewhere - a scrubber that removes SO2 but consumes huge electricity may
raise total emissions. **Life-cycle assessment (LCA)** takes the
**cradle-to-grave** view: it tallies environmental impacts across a
product's whole life - raw materials, manufacturing, use, and end of life -
so you optimize the system, not one stage.

LCA is standardized in **ISO 14040/14044** and has four phases:

- **Goal and scope** - what you are studying and the **functional unit**
  (the basis for comparison, e.g. "1 liter of packaged beverage delivered").
- **Inventory analysis (LCI)** - list every input (energy, materials) and
  output (emissions, waste) across the life cycle.
- **Impact assessment (LCIA)** - translate the inventory into impact
  categories: global warming, acidification, eutrophication, water use.
- **Interpretation** - find the hotspots and check the conclusions.

Everything is normalized to the **functional unit** so alternatives are
compared on equal terms:

```text
Compare two cups per one use (the functional unit).

Paper cup:      18 g CO2e per use (made, used once, landfilled)
Ceramic mug:    packed 1050 g CO2e to make; 12 g CO2e per wash

Break-even number of uses N where the mug ties the paper cup:
1050 + 12 N = 18 N
1050 = 6 N
N = 175 uses

Below 175 uses the paper cup wins; above it, the mug wins.
Conclusion depends entirely on the functional unit and lifetime.
```

```mermaid
graph LR
    RAW["Raw material extraction"] --> MFG["Manufacturing"]
    MFG --> USE["Use phase"]
    USE --> EOL["End of life"]
    EOL --> REC["Recycle or dispose"]
    FU["Functional unit"] --> LCIA["Impact per functional unit"]
```

Remember: LCA stops you from shifting burdens between stages. Define the
functional unit, inventory the whole life, and compare on that basis.
