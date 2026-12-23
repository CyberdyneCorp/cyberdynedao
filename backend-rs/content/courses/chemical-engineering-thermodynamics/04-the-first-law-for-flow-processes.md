# The first law for flow processes

The **first law** is conservation of energy. For a **closed system** it is
`dU = dQ - dW`. But chemical plants run **open systems** - fluid flows
continuously through pumps, turbines, heat exchangers, and reactors - so we
need the **control-volume** form.

At **steady state**, the energy balance on an open system with one inlet
and one outlet is the **steady-flow energy equation**:

```text
Q - Ws = dH + d(u^2 / 2) + g*dz      (per unit mass)

Q   = heat added to the fluid
Ws  = shaft work done BY the fluid
dH  = enthalpy change (outlet minus inlet)
d(u^2/2) = kinetic energy change
g*dz = potential energy change
```

The key insight: fluid crossing a boundary carries **enthalpy** H = U + PV,
not just internal energy, because the flowing stream also does **flow work**
(PV) pushing itself across the boundary. That is why open-system balances
are written in H, not U.

For most process units, kinetic and potential terms are negligible, so the
balance simplifies to `Q - Ws = dH`. This gives fast results:

```text
Adiabatic turbine (Q = 0):   Ws = -dH = H_in - H_out
Pump/compressor (Q = 0):     Ws = -dH  (work input, dH > 0)
Heat exchanger (Ws = 0):     Q = dH
Throttle valve (Q = 0, Ws = 0):  dH = 0  (isenthalpic)
```

A **throttling valve** is isenthalpic: enthalpy is conserved, and for a
real gas the temperature usually drops (the **Joule-Thomson effect**),
which is how refrigeration and gas liquefaction cycles work.

```mermaid
graph LR
    IN["Inlet stream H in"] --> CV["Control volume unit"]
    Q["Heat Q added"] --> CV
    CV --> OUT["Outlet stream H out"]
    CV --> WS["Shaft work Ws out"]
    CV --> BAL["Q minus Ws equals delta H"]
```

Remember: for flowing systems the energy currency is **enthalpy**, and at
steady state `Q - Ws = dH` sizes almost every heater, cooler, pump, and
turbine on the flowsheet.
