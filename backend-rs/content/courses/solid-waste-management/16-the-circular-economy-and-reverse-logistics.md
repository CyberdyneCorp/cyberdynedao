# The circular economy and reverse logistics

The stages so far still assume a mostly **linear** economy: take, make,
use, dispose. The **circular economy** redesigns the system so materials
keep cycling - the goal is to reduce the waste that reaches the bottom of
the hierarchy at all. It rests on the **waste hierarchy**, most-preferred
first:

1. **Prevent / reduce** - do not create the waste (best of all).
2. **Reuse** - use the item again as-is.
3. **Recycle** - reprocess the material.
4. **Recover** - extract energy (composting, digestion, waste-to-energy).
5. **Dispose** - landfill, only as a last resort (worst).

The policy engine that pushes responsibility upstream is **Extended
Producer Responsibility (EPR)**: producers are made responsible for their
products after use, which incentivises durable, recyclable design. In
Brazil the PNRS implements EPR through **reverse logistics** (logistica
reversa) - obligatory take-back systems that return specific products to
the productive chain. Priority streams include:

- Pesticide packaging, batteries, tyres, lubricating oils, fluorescent
  lamps, and electronics (WEEE) - plus **sectoral agreements** (acordos
  setoriais) that share responsibility among government, producers and
  consumers.

Circularity is measured by **diversion** and **circularity rate** - how
much material is kept out of disposal and cycled back:

```text
Circularity indicators (city-scale, per day)
  Total MSW generated:        270 t
  Recycled (materials back):   55 t
  Composted / digested:        40 t
  Landfilled (disposed):      175 t

  Diversion rate = (recycled + composted) / total
                 = (55 + 40) / 270 = 95 / 270 = 35.2 percent

  Landfill dependence = 175 / 270 = 64.8 percent
  Goal: shift tonnes up the hierarchy -> diversion up, disposal down
```

```mermaid
graph TD
    DESIGN["Design for durability and recyclability"] --> USE["Use and reuse"]
    USE --> RETURN["Reverse logistics take back"]
    RETURN --> REPROCESS["Recycle or remanufacture"]
    REPROCESS --> DESIGN
    USE --> RESIDUAL["Residual only"]
    RESIDUAL --> DISPOSE["Landfill last resort"]
```

Remember: the circular economy inverts the whole course - instead of
managing waste at the end of pipe, it designs waste out at the start.
Reverse logistics and EPR are the mechanisms that make producers share the
job, turning the linear line into a loop.
