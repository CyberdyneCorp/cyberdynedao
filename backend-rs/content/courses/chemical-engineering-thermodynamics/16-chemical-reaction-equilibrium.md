# Chemical reaction equilibrium

Kinetics tells you how *fast* a reaction goes; **thermodynamics** tells you
how *far* it can go before it stops at **equilibrium**. A reactor design
starts with the equilibrium limit, then kinetics decides whether you can
reach it in a reasonable size.

Equilibrium is set by the **standard Gibbs energy change of reaction**,
`delta G0`, through the **equilibrium constant** K:

```text
delta G0(T) = -RT * ln(K)

K = exp( -delta G0 / (RT) )

delta G0 < 0  ->  K > 1   equilibrium favors products
delta G0 > 0  ->  K < 1   equilibrium favors reactants
```

K links to **activities** (for gases, fugacities; near-ideal, partial
pressures). For a general reaction with stoichiometric coefficients nu_i
(positive for products, negative for reactants):

```text
K = product_i ( a_i ^ nu_i )

For ideal gases:   K = product_i ( (P_i / P_ref) ^ nu_i )
```

Temperature dependence follows the **van 't Hoff equation** - and this is
where Le Chatelier's principle becomes quantitative:

```text
van 't Hoff:

d(ln K) / dT = delta H0 / (R * T^2)

delta H0 < 0 (exothermic):  K falls as T rises  -> heat up hurts conversion
delta H0 > 0 (endothermic): K rises as T rises  -> heat helps conversion
```

That is why **ammonia synthesis** (exothermic) runs at only moderate
temperature but very high pressure: raising T lowers K, but raising P shifts
the mole-reducing reaction toward product. To find the actual composition,
introduce the **extent of reaction** xi, write every mole number as
`n_i = n_i0 + nu_i * xi`, and solve the K expression for xi.

```mermaid
graph TD
    DG["Standard Gibbs energy delta G0"] --> K["Equilibrium constant K"]
    K --> POS["K greater than 1 favors products"]
    K --> NEG["K less than 1 favors reactants"]
    TEMP["Temperature change"] --> VH["van t Hoff shifts K"]
    PRES["Pressure and moles"] --> LC["Le Chatelier shift"]
    K --> XI["Solve extent of reaction xi"]
    XI --> COMP["Equilibrium composition"]
```

Remember: `delta G0 = -RT ln K` fixes the equilibrium constant, **van 't
Hoff** tells you how K moves with temperature, and solving for the **extent
of reaction** gives the equilibrium composition your reactor design targets.
