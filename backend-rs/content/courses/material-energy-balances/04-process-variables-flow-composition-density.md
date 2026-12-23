# Process variables: flow, composition, density

Balances are written in terms of a handful of **process variables**. You
must be fluent in what each means and how they convert.

**Flow rate** - how much of a stream passes per unit time. Two flavours:

- **Mass flow** (kg/h) and **molar flow** (kmol/h). Convert with molar
  mass: `n = m / M`.
- **Volumetric flow** (m3/h) links to mass flow through **density**:
  `mass flow = density x volumetric flow`.

**Composition** - the makeup of a mixture. Two bases that must never be
confused:

- **Mass fraction** `w_i = mass of i / total mass`.
- **Mole fraction** `x_i = moles of i / total moles`.
- Each set sums to 1: `sum(w_i) = 1` and `sum(x_i) = 1`. That
  "fractions sum to one" is itself an equation you use to close balances.

**Density** `rho = mass / volume` ties the mass world to the volume
world. For gases, the ideal gas law `PV = nRT` plays the density role.

Convert a stream from mass to mole basis (basis: 100 kg):

```text
Stream: 60 percent methanol (M=32), 40 percent water (M=18) by mass
Basis: 100 kg
  methanol: 60 kg / 32 = 1.875 kmol
  water:    40 kg / 18 = 2.222 kmol
  total moles = 4.097 kmol
  x_methanol = 1.875 / 4.097 = 0.458
  x_water    = 2.222 / 4.097 = 0.542   (check: 0.458 + 0.542 = 1.000)
```

Notice mass fraction 0.60 became mole fraction 0.458 - the two bases are
not interchangeable.

```mermaid
graph LR
    V["Volumetric flow"] -->|"times density"| M["Mass flow"]
    M -->|"divide by molar mass"| N["Molar flow"]
    M --> W["Mass fractions sum to one"]
    N --> X["Mole fractions sum to one"]
```

Remember: state your **basis**, keep mass and mole bases separate, and
use `sum of fractions = 1` as a genuine equation.
