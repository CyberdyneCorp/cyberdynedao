# Non-isothermal reactors and the energy balance

Reactions release or absorb heat, and the rate depends exponentially on
temperature through Arrhenius. So temperature and conversion are
**coupled**: you cannot solve the mole balance alone - you must solve it
**simultaneously with an energy balance**. This is where reactor design
gets genuinely hard, and where safety lives.

The steady-state energy balance for a flow reactor balances heat generated
by reaction against heat removed and the sensible heat of the streams:

```text
Q_removed  -  ( -Delta_H_rxn ) * ( -r_A ) * V  =  sum( F_i * Cp_i ) * dT

  Delta_H_rxn : heat of reaction (negative = exothermic)
  Q_removed   : duty of the cooling jacket or coils
  Cp_i        : heat capacities of the streams

adiabatic case (Q = 0): a linear T-vs-X relation
    T = T_0 + ( (-Delta_H_rxn) * X ) / ( sum theta_i Cp_i )
```

The dangerous feedback: for an **exothermic** reaction, a rise in T raises
the rate (Arrhenius), which releases **more** heat, which raises T
further. If heat removal cannot keep up, the temperature runs away - a
**thermal runaway**. Managing this is the core of reactor safety (ASME
BPVC vessels, relief sizing, DIERS methodology).

**Multiple steady states** are the signature of this coupling. Plotting a
sigmoidal **heat-generated** curve `G(T)` against a straight
**heat-removed** line `R(T)` for a CSTR, they can cross at up to **three**
points. The outer two are stable; the middle one is unstable. Which one
the reactor settles at depends on start-up and cooling.

```python
import numpy as np
# adiabatic temperature rise for an exothermic reaction
dH = -80_000.0     # J/mol (exothermic)
X = 0.80
sum_theta_Cp = 250.0   # J/(mol K), per mole of A fed
T0 = 350.0             # K
T = T0 + (-dH) * X / sum_theta_Cp
print(f"adiabatic exit temperature = {T:.0f} K")  # ~606 K - very hot
```

```mermaid
graph TD
    RXN["Exothermic reaction"] --> HEAT["Releases heat"]
    HEAT --> TUP["Temperature rises"]
    TUP --> RATE["Arrhenius rate increases"]
    RATE --> HEAT
    COOL["Cooling duty Q removed"] --> BAL["Heat balance"]
    HEAT --> BAL
    BAL --> STABLE["Stable point or runaway"]
```

Remember: non-isothermal design solves the mole and energy balances
**together**. Exothermic reactions have a positive-feedback loop that can
run away, they can show multiple steady states, and adequate heat removal
is a safety requirement, not an optimization.
