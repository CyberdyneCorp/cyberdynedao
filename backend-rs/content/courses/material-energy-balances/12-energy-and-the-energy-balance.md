# Energy and the energy balance

Mass is only half the accounting. The **first law of thermodynamics** for
an **open system** (streams flowing in and out) balances energy the same
way mass was balanced. At **steady state** the general open-system energy
balance is:

```text
Q - Ws = dH + dEk + dEp

Q   = heat added to the system      (positive = heat in)
Ws  = shaft work done BY the system (positive = work out)
dH  = change in enthalpy of the streams (out minus in)
dEk = change in kinetic energy
dEp = change in potential energy
```

For most chemical process units the kinetic and potential terms are
negligible next to the thermal terms, and there is no shaft work, so it
simplifies to the workhorse form:

```text
Q = dH = H_out - H_in
```

Heat in equals the enthalpy the streams gained. This is why **enthalpy**
(the next lesson) is the central property - it carries the thermal energy
of flowing streams.

Sign convention matters: `Q > 0` means heat flows **into** the system
(**endothermic** duty, a heater); `Q < 0` means heat flows **out** (an
**exothermic** duty, a cooler). Getting the sign wrong flips a heater into
a cooler.

Worked sensible-heat duty - heat a water stream:

```text
Heat 500 kg/h of liquid water from 25 C to 80 C.
  cp of liquid water = 4.18 kJ/(kg C)
  Q = m x cp x (T_out - T_in)
    = 500 x 4.18 x (80 - 25)
    = 500 x 4.18 x 55
    = 114,950 kJ/h  (about 31.9 kW)
Q is positive: heat is added, as expected for a heater.
```

```mermaid
graph LR
    IN["Feed stream H in"] --> UNIT["Process unit"]
    Q["Heat Q added"] --> UNIT
    UNIT --> OUT["Product stream H out"]
    UNIT --> WS["Shaft work Ws"]
```

Remember: at steady state, with kinetic, potential and work terms
dropped, `Q = H_out - H_in`. Keep the sign convention straight - positive
Q is heat in.
