# Polymerization reactor engineering

Choosing and running the reactor is where chemistry meets chemical
engineering. Polymerizations are strongly **exothermic** and the reacting
mass becomes very **viscous**, so heat removal and mixing dominate the
design.

Four common **process types** decide where the polymer lives:

- **Bulk (mass)** - monomer plus initiator, no solvent. High purity but
  hard to cool as viscosity soars; risk of runaway (the **gel effect**).
- **Solution** - reaction in a solvent that carries away heat and lowers
  viscosity, at the cost of a separation step later.
- **Suspension** - monomer droplets dispersed in water; each droplet is a
  tiny bulk reactor and the water removes heat. Gives beads.
- **Emulsion** - monomer, water, and surfactant micelles; gives high
  molecular weight and a latex, used for paints and adhesives.

Two idealized reactor models bracket real behaviour:

- **Batch / plug-flow** - all molecules see the same reaction history, so
  the molecular-weight distribution is narrower.
- **Continuous stirred tank (CSTR)** - a broad **residence-time
  distribution** means molecules spend very different times reacting,
  broadening the distribution.

```mermaid
graph TD
    FEED["Monomer and initiator"] --> RX["Reactor"]
    RX --> HEAT["Remove exothermic heat"]
    RX --> MIX["Mix rising viscosity"]
    HEAT --> CTRL["Temperature control"]
    MIX --> CTRL
    CTRL --> PROD["Polymer product"]
    CTRL --> RUN["Avoid thermal runaway"]
```

A worked **heat-removal balance** shows why cooling is the constraint:

```text
Heat released by reaction must be removed by the jacket
    Q_rxn = (-dNm/dt) * (-dH_rxn)
    Q_removed = U * A * (T_reactor - T_coolant)

Example (per m3 basis):
    rate of monomer consumed = 2.0 mol/(L.s) = 2000 mol/(m3.s)
    heat of polymerization    = 90,000 J/mol
    Q_rxn = 2000 * 90,000 = 1.8e8 W/m3

With U = 500 W/(m2.K), driving force dT = 30 K:
    area needed per m3 = Q_rxn / (U*dT)
                       = 1.8e8 / (500 * 30) = 12,000 m2/m3
```

That impossibly large area per unit volume is exactly why bulk reactors
are diluted, staged, or run as thin films - heat transfer, not chemistry,
sets the limit.

Remember: polymer reactor design is governed by removing reaction heat and
mixing a thickening mass; the process type and reactor model together set
the product's molecular-weight distribution.
