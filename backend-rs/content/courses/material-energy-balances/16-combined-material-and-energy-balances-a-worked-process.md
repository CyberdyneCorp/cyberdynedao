# Combined material and energy balances (a worked process)

Real design needs **both** balances at once: solve the material balance
first to get all stream flows and compositions, then use those flows in
the energy balance to size the heat duty. Mass gives you the amounts;
energy gives you the heating or cooling to buy.

The combined procedure:

1. **Flowchart and basis** - label every stream.
2. **Material balance** - solve for all unknown flows and compositions.
3. **Reference state** - choose it for the energy balance.
4. **Enthalpy of each stream** - sensible plus latent, relative to the
   reference, using the flows from step 2.
5. **Energy balance** - `Q = H_out - H_in` (plus reaction heat if a
   reaction runs) to get the duty.

Worked example - an **evaporator** concentrating a salt solution:

```text
MATERIAL BALANCE (steady state, no reaction)
Feed F: 1000 kg/h, 10 percent salt, enters at 25 C.
Product L: concentrated to 30 percent salt.
Vapor V: pure water boiled off.
  Salt balance:  0.10 x 1000 = 0.30 x L  ->  L = 333.3 kg/h
  Total balance: 1000 = L + V  ->  V = 1000 - 333.3 = 666.7 kg/h

ENERGY BALANCE (reference: liquid water and feed at 25 C; boiling 100 C)
Approx with cp,soln = 4.0 kJ/(kg C), dHvap = 2257 kJ/kg:
  1) heat feed 25 -> 100 C:  1000 x 4.0 x (100 - 25) = 300,000 kJ/h
  2) vaporize 666.7 kg/h water: 666.7 x 2257 = 1,504,700 kJ/h
  Q = 300,000 + 1,504,700 = 1,804,700 kJ/h  (about 501 kW of steam duty)
```

Material balance sized the streams (333 kg/h product, 667 kg/h vapor);
the energy balance then sized the reboiler duty (about 501 kW) - exactly
what you would specify a heat exchanger and steam supply against.

```mermaid
graph LR
    F["Feed 1000 kg per h 10 percent salt"] --> EV["Evaporator"]
    STEAM["Steam duty Q"] --> EV
    EV --> V["Vapor 667 kg per h water"]
    EV --> L["Product 333 kg per h 30 percent salt"]
```

Remember: material balance first for the flows, energy balance second for
the duty. Together they turn a process sketch into equipment you can
specify - the foundation everything else in chemical engineering builds
on.
