# Material balances with chemical reaction

When a reaction runs, **total mass is still conserved**, but individual
species are generated and consumed, so `Input = Output` fails for each
species. You track the reaction with a few standard quantities.

- **Limiting reagent** - the reactant that would run out first given the
  feed ratio versus the **stoichiometric** ratio. Everything else is in
  **excess**. Percent excess is measured against what the limiting reagent
  needs.
- **Conversion** `X = (reactant consumed) / (reactant fed)`. It says how
  far the reaction proceeds toward completion.
- **Yield** and **selectivity** matter when side reactions exist:
  yield compares product actually made to the maximum possible; selectivity
  compares the desired product to an undesired one.

A clean bookkeeping tool is the **extent of reaction** `xi`: for a species
`i` with stoichiometric coefficient `nu_i` (negative for reactants,
positive for products), `n_i,out = n_i,in + nu_i * xi`. One `xi` closes
every species.

Worked example - ammonia synthesis `N2 + 3 H2 -> 2 NH3`:

```text
Feed: 100 kmol N2, 300 kmol H2 (stoichiometric ratio 1:3, so neither is
in excess). Nitrogen conversion X = 0.20.
  N2 consumed = 0.20 x 100 = 20 kmol  ->  extent xi = 20 kmol
  N2 out = 100 - 1(20) = 80 kmol
  H2 out = 300 - 3(20) = 240 kmol
  NH3 out = 0 + 2(20) = 40 kmol
  Total out = 80 + 240 + 40 = 360 kmol   (moles fell: gas count drops)
Mass check (M: N2=28, H2=2, NH3=17):
  in  = 100(28) + 300(2) = 2800 + 600 = 3400 kg
  out = 80(28) + 240(2) + 40(17) = 2240 + 480 + 680 = 3400 kg   OK
```

Note **moles are not conserved** (400 kmol in, 360 out) but **mass is** -
the classic reactive-balance signature.

```mermaid
graph LR
    N["Nitrogen feed"] --> RX["Reactor N2 plus 3 H2"]
    H["Hydrogen feed"] --> RX
    RX --> A["Ammonia product"]
    RX --> U["Unreacted N2 and H2"]
```

Remember: identify the limiting reagent, use conversion or extent to get
generation and consumption, and always confirm **mass** (not moles)
balances.
