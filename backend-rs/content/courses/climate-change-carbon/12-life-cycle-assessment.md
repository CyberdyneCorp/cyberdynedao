# Life-cycle assessment

An organizational inventory counts a company's emissions; a **life-cycle
assessment (LCA)** counts the impacts of a **product or service across its
whole life** - raw materials, manufacture, distribution, use and
end-of-life. It exists to avoid **burden shifting**: an electric car that
looks clean in use may carry heavy emissions in battery manufacture, and
only a life-cycle view catches that.

LCA is standardized by **ISO 14040 and 14044** in four phases:

1. **Goal and scope** - define the question, the **functional unit** (the
   quantified service, e.g. "1000 km driven" or "1 litre of packaged
   drink delivered"), and the **system boundary** (cradle-to-gate,
   cradle-to-grave, or cradle-to-cradle).
2. **Inventory analysis (LCI)** - tally every input (energy, water,
   materials) and output (emissions, waste) across the boundary.
3. **Impact assessment (LCIA)** - translate that inventory into impact
   categories: global warming, acidification, eutrophication, water use,
   toxicity.
4. **Interpretation** - identify hotspots, test assumptions, and conclude.

Everything is normalized to the **functional unit**:

```text
Carbon footprint per functional unit:

  Impact per FU = Total life-cycle emissions / number of functional units

Example - two coffee cups, functional unit = "1 serving of coffee":
  Single-use paper cup: 0.11 kg CO2e per serving (made and discarded each time)
  Reusable ceramic mug: 0.31 kg CO2e to make + 0.012 kg CO2e per wash

  Break-even number of uses N where reusable beats single-use:
    0.31 + 0.012 N  =  0.11 N
    0.31            =  0.098 N
    N               =  about 3.2 uses

  So after ~4 uses the reusable mug wins - a result only LCA reveals.
```

The **choice of functional unit and boundary decides the answer**, so
they must be stated up front. A cradle-to-gate study (factory gate) and a
cradle-to-grave study (including use and disposal) can rank the same two
products differently.

```mermaid
graph LR
    GOAL["Goal and functional unit"] --> BOUND["System boundary"]
    BOUND --> LCI["Inventory of inputs and outputs"]
    LCI --> LCIA["Impact assessment categories"]
    LCIA --> INTERP["Interpretation and hotspots"]
    INTERP --> GOAL
```

Remember: LCA compares products on a **functional unit** across the whole
life cycle, so improvements in one stage are not just shifting burden to
another.
