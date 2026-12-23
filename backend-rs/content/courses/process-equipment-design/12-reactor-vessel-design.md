# Reactor vessel design

The **reactor** is where the chemistry happens, and its design couples
three things at once: **reaction kinetics** (how fast), **volume and
residence time** (how long the fluid stays), and **heat management** (most
reactions release or absorb heat that must be moved). Get any one wrong
and conversion, safety or selectivity suffer.

Two idealized flow patterns bracket real reactors:

- **CSTR** (continuous stirred-tank reactor) - well mixed, uniform
  composition; simple, good for liquids and for slow reactions.
- **PFR** (plug-flow reactor) - fluid moves as plugs with no back-mixing,
  usually a tube; gives higher conversion per volume for most kinetics.

Sizing starts from the **design equation** for the chosen type, using the
**rate law** (often **Arrhenius** for the temperature dependence):

```text
Rate law (first order):     -r_A = k * C_A,      k = A * exp(-Ea / (R*T))

CSTR volume (from mole balance):
    V = F_A0 * X / (-r_A at outlet conditions)

Worked example (liquid, first-order, CSTR):
  Feed F_A0 = 2.0 mol/s,  inlet C_A0 = 1.0 mol/L,  target conversion X = 0.80
  k = 0.05 1/s at the operating temperature
  Outlet C_A = C_A0 (1 - X) = 1.0 * 0.20 = 0.20 mol/L
  -r_A = k * C_A = 0.05 * 0.20 = 0.010 mol/(L s)
  V = F_A0 * X / (-r_A) = (2.0 * 0.80) / 0.010 = 160 L  = 0.16 m3

  Residence time tau = V / Q, with Q = F_A0 / C_A0 = 2.0 / 1.0 = 2.0 L/s
     tau = 160 / 2.0 = 80 s
```

The **heat** side is what makes a reactor a demanding vessel:

- **Exothermic** reactions must have heat removed or the temperature runs
  away - the rate rises with temperature (Arrhenius), which raises the
  heat release, which raises the temperature: a **thermal runaway**. You
  provide a **jacket or internal coils** and check the cooling can beat the
  worst-case heat generation.
- Mechanically the vessel is still an **ASME pressure vessel**, now with an
  **agitator** (power and shaft design), jacket, and nozzles for feed,
  product, relief and instruments - plus a **relief system** sized for the
  runaway or external-fire case.

```mermaid
graph TD
    KIN["Kinetics rate law and Arrhenius"] --> TYPE["Choose CSTR or PFR"]
    TYPE --> VOL["Volume from the design equation"]
    VOL --> TAU["Residence time volume over flow"]
    HEAT["Heat of reaction"] --> COOL["Jacket or coils sized to remove heat"]
    COOL --> RELIEF["Relief system for runaway or fire"]
    VOL --> MECH["ASME vessel with agitator and nozzles"]
```

Remember: kinetics and the design equation set the volume, flow sets the
residence time, and heat removal plus relief keep an exothermic reactor
from running away.
