# Refinery integration and economics

A refinery is not a set of independent units - it is an **integrated
system** where one unit's product is the next unit's feed, and the whole
thing has to make money. Two ideas govern how a refinery is designed and
run: **configuration** and **margin**.

**Configuration** describes how much conversion a refinery has:

- **Topping** - distillation only; makes cuts, upgrades nothing.
- **Hydroskimming** - distillation plus reforming and hydrotreating;
  cleans and adds octane but cannot convert heavy residue.
- **Conversion (cracking)** - adds an FCC or hydrocracker to turn heavy
  gas oil into light products.
- **Deep conversion (coking)** - adds a coker to destroy vacuum residue,
  pushing overall light-product yield toward the whole barrel.

More conversion costs more capital but captures the spread between cheap
heavy feed and valuable light products.

The single most watched economic number is the **crack spread**: the
value of the products minus the cost of the crude. A common proxy is the
**3-2-1 crack spread** - three barrels of crude yielding two of gasoline
and one of distillate:

```python
# 3-2-1 crack spread per barrel of crude ($/bbl)
crude       = 80.0    # $/bbl WTI
gasoline    = 105.0   # $/bbl (2 of 3 barrels)
distillate  = 120.0   # $/bbl (1 of 3 barrels)

gross = (2 * gasoline + 1 * distillate) - 3 * crude
crack_spread = gross / 3
print(round(crack_spread, 2))   # -> 30.0 $/bbl gross margin
```

The **net cash margin** subtracts operating costs - the biggest of which
is **energy**, since a refinery burns a few percent of its own throughput
for process heat. Refiners also arbitrage between fuels and
**petrochemicals**: when olefin and aromatic margins beat fuel margins,
an integrated site routes propylene, benzene or naphtha to the chemical
plant instead of the gasoline pool. **Linear programming (LP)** models
optimize this blend of crude selection, unit severity and product routing
across the whole site every day.

```mermaid
graph TD
    CRUDE["Crude selection"] --> CONFIG["Refinery configuration"]
    CONFIG --> UNITS["Integrated units feed each other"]
    UNITS --> FUELS["Fuel products"]
    UNITS --> PETRO["Petrochemical feedstocks"]
    FUELS --> MARGIN["Crack spread margin"]
    PETRO --> MARGIN
    MARGIN --> LP["LP optimization every day"]
    LP --> CRUDE
```

Remember: refinery economics is configuration plus margin. Deeper
conversion captures the light-heavy spread; the crack spread and net cash
margin measure the money; and LP optimization continuously routes each
molecule to fuels or petrochemicals to maximize the value of the barrel.
