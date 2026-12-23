# Polymerization mechanisms (chain and step growth)

Two fundamentally different mechanisms build polymer chains, and they
behave in almost opposite ways.

**Chain-growth (addition) polymerization** adds monomers one at a time to
a small number of active chain ends. A typical **free-radical** route has
three stages:

- **Initiation** - an initiator (e.g. a peroxide) decomposes into radicals
  that add to a monomer's double bond, creating an active chain end.
- **Propagation** - the active end rapidly adds monomer after monomer;
  **high-molecular-weight chains form almost instantly**.
- **Termination** - two radicals combine or disproportionate, ending
  growth. Monomer that has not yet reacted is still full-length monomer.

At any moment you have full-size chains plus unreacted monomer; conversion
climbs over time but chain length is high from the start. Polyethylene,
polystyrene, PVC, and PMMA are made this way.

**Step-growth (condensation) polymerization** lets **any** two molecules
with reactive ends react with each other - monomer with monomer, dimer
with trimer, and so on. Chains grow slowly and steadily, and **high
molecular weight appears only at very high conversion**. Nylon and PET
(polyester) are classic examples; many step reactions release a small
molecule such as water.

```mermaid
graph LR
    subgraph CHAIN["Chain growth"]
    I["Initiation"] --> PR["Propagation fast"]
    PR --> TE["Termination"]
    end
    subgraph STEP["Step growth"]
    M["Monomers react in any pair"] --> OL["Oligomers combine"]
    OL --> HI["High MW only near full conversion"]
    end
```

The **Carothers equation** captures the step-growth contrast - average
chain length is set by the fractional conversion p of functional groups:

```text
Carothers equation (step growth, stoichiometric)
    Xn = 1 / (1 - p)          Xn = number-average degree of polymerization

p = 0.90  ->  Xn = 1 / 0.10 = 10       (still short chains)
p = 0.99  ->  Xn = 1 / 0.01 = 100      (useful polymer)
p = 0.999 ->  Xn = 1 / 0.001 = 1000    (needs near-perfect conversion)
```

Remember: chain growth makes long chains early and consumes monomer
gradually; step growth needs near-complete reaction before chains get long.
