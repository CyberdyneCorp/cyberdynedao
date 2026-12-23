# Thermodynamic properties and departure functions

Energy and entropy balances need **enthalpy H, entropy S, and Gibbs energy
G** for real fluids at real conditions. We build them from measurable data
using two tools: the **residual (departure) function** and the **fugacity**.

An ideal gas is easy: its H depends only on temperature, computed from the
**heat capacity** Cp. The trick is to correct that ideal value for real
behavior with a **departure function**, which an equation of state
supplies:

```text
Real property = ideal-gas property + departure

H(T,P)  = H_ideal(T)  + H_departure(T,P)
S(T,P)  = S_ideal(T,P) + S_departure(T,P)

Departure = (real value) - (ideal-gas value at the same T and P)
```

So to get the enthalpy change across a compressor, a simulator: (1)
computes the ideal-gas enthalpy change from Cp integrated over T, then (2)
adds the departure terms from the EOS at the inlet and outlet states. No
real gas is ever assumed ideal in the final numbers.

The **Maxwell relations** (from the exactness of the property differentials)
let us express hard-to-measure quantities in terms of PVT data. For
example, the temperature dependence of entropy at constant T uses only an
equation of state:

```text
(dS/dP)_T = -(dV/dT)_P        one Maxwell relation

Given an EOS V(T,P), this integrates to the entropy departure.
```

For phase and reaction equilibrium the central property is the **fugacity**
f - an "effective pressure" that makes the real-gas chemical potential look
like the ideal-gas one. The **fugacity coefficient** phi = f/P is 1 for an
ideal gas and is computed from an EOS:

```text
mu_real - mu_ideal = RT * ln(f / P) = RT * ln(phi)

phi = 1     ideal gas
phi != 1    real fluid, from the EOS
```

Fugacity is the quantity that must be **equal in every phase** at
equilibrium - the bridge to the next lessons.

```mermaid
graph TD
    CP["Heat capacity Cp data"] --> IDEAL["Ideal gas H and S"]
    EOS["Equation of state"] --> DEP["Departure functions"]
    IDEAL --> REAL["Real H S and G"]
    DEP --> REAL
    REAL --> FUG["Fugacity and phi"]
    FUG --> EQUIL["Used in phase and reaction equilibrium"]
```

Remember: real properties are the ideal-gas value plus an EOS-based
departure, and **fugacity** is the property that governs equilibrium
between phases and in reactions.
