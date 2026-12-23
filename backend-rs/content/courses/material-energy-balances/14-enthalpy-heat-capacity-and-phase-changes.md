# Enthalpy, heat capacity and phase changes

Enthalpy `H` is only meaningful as a **change** relative to a chosen
**reference state**, because there is no absolute zero of enthalpy. You
pick a reference (temperature, phase) and compute every stream's enthalpy
relative to it. Two kinds of enthalpy change appear:

- **Sensible heat** - warming or cooling within a single phase. The
  **heat capacity** `cp` (kJ/(mol C) or kJ/(kg C)) gives
  `dH = integral of cp dT`, or simply `dH = cp * (T2 - T1)` when `cp` is
  roughly constant.
- **Latent heat** - a **phase change** at constant temperature. Melting
  absorbs the **heat of fusion**; boiling absorbs the **heat of
  vaporization** `dHvap`. Crucially, **temperature does not change during
  a phase change** - all the heat goes into the transition.

To move a stream between two states you add the pieces along a path:
sensible heat to the transition temperature, then latent heat for the
phase change, then sensible heat onward. Because enthalpy is a **state
function**, the path you choose does not matter - only the endpoints do.

Worked example - fully vaporize and superheat water (path method):

```text
Take 1 kg water from liquid at 25 C to steam at 120 C, at 1 atm.
  Step 1  liquid 25 C -> liquid 100 C:
     m x cp,liq x dT = 1 x 4.18 x (100 - 25) = 313.5 kJ
  Step 2  boil at 100 C (latent, T constant):
     m x dHvap = 1 x 2257 = 2257 kJ
  Step 3  vapor 100 C -> vapor 120 C:
     m x cp,vap x dT = 1 x 1.90 x (120 - 100) = 38 kJ
  Total dH = 313.5 + 2257 + 38 = 2608.5 kJ
```

The latent step dwarfs the sensible steps - phase change carries most of
the energy, which is why boilers and condensers dominate plant heat duty.

```mermaid
graph LR
    L1["Liquid 25 C"] -->|"sensible heat"| L2["Liquid 100 C"]
    L2 -->|"latent heat of vaporization"| V1["Vapor 100 C"]
    V1 -->|"sensible heat"| V2["Vapor 120 C"]
```

Remember: choose a reference state, add sensible plus latent heat along a
convenient path (enthalpy is a state function), and remember temperature
stays constant through a phase change.
