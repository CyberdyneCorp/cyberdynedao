# Units, dimensions and engineering quantities

Every quantity a chemical engineer handles has a **dimension** (mass,
length, time, temperature, amount) and is expressed in **units**. Getting
units right is not bookkeeping - it is safety-critical. NASA lost the Mars
Climate Orbiter in 1999 because two teams mixed metric and imperial units.
In a plant, a units error can mean an overpressured vessel.

Core ideas:

- **SI base units** - the international standard: kilogram, metre, second,
  kelvin, mole, ampere. Derived units follow: force in newtons, pressure
  in pascals (1 Pa = 1 N/m^2), energy in joules, power in watts.
- **Dimensional homogeneity** - every term in a valid equation must have
  the same dimensions. If the two sides of your equation do not match
  dimensionally, the equation is wrong. This is a free error-check on any
  formula.
- **Unit conversion** - carry units through the calculation and cancel
  them like algebra; the units that survive tell you if you did it right.
- **The mole** - chemical engineers count molecules in **moles**, because
  reactions balance by moles, not by mass.

**Dimensionless numbers** are especially powerful: ratios with no units
that capture the physics of a situation and let results scale across
sizes. The **Reynolds number** predicts whether flow is laminar or
turbulent:

```python
# Reynolds number: rho*v*D / mu  (dimensionless)
rho = 1000.0     # density, kg/m^3   (water)
v   = 2.0        # velocity, m/s
D   = 0.05       # pipe diameter, m
mu  = 1.0e-3     # viscosity, Pa*s

Re = rho * v * D / mu
print(Re)                       # 100000.0
print("turbulent" if Re > 4000 else "laminar")   # turbulent
```

Other key ones: **Nusselt** (convective heat transfer), **Sherwood**
(mass transfer), **Prandtl** and **Schmidt**. They recur throughout the
transport courses.

```mermaid
graph TD
    QTY["Engineering quantity"] --> DIM["Dimension mass length time"]
    QTY --> UNIT["Units SI base and derived"]
    UNIT --> CHECK["Dimensional homogeneity check"]
    UNIT --> CONV["Unit conversion cancel like algebra"]
    DIM --> DIMLESS["Dimensionless numbers"]
    DIMLESS --> RE["Reynolds laminar or turbulent"]
```

Remember: track your units and check dimensional homogeneity every time.
It is the cheapest, most reliable error-catcher in engineering.
