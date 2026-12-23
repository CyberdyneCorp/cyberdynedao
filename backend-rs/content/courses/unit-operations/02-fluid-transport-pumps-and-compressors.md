# Fluid transport, pumps and compressors

Every plant has to **move fluids** through pipes against friction and
elevation. The tool for liquids is the **pump**; for gases it is the
**compressor** or **fan**. Sizing them starts from the **mechanical
energy balance** - how much head the machine must add.

Two ideas dominate. First, **friction loss** depends on flow regime,
captured by the **Reynolds number** Re = rho*v*D/mu: below about 2100 the
flow is **laminar**, above about 4000 it is **turbulent**, which sets the
friction factor. Second, a pump adds **head** (energy per unit weight,
in metres), and the operating point is where the **pump curve** crosses
the **system curve**.

For liquids, guard against **cavitation**: the available suction head
**NPSHA** must exceed the pump's required **NPSHR**, or vapour bubbles
form and collapse, damaging the impeller.

A worked pump sizing using the mechanical energy balance:

```text
Duty:   Q = 0.020 m3/s of water (rho = 1000 kg/m3)
Static lift:            dz = 15 m
Friction head loss:     hf = 6 m  (from friction factor and pipe length)
Velocity/pressure terms negligible between two open tanks.

Total dynamic head:
  H = dz + hf = 15 + 6 = 21 m

Hydraulic power:
  P_hyd = rho * g * Q * H
        = 1000 * 9.81 * 0.020 * 21 = 4120 W = 4.12 kW

Apply pump efficiency eta = 0.65:
  P_shaft = P_hyd / eta = 4.12 / 0.65 = 6.3 kW

So specify roughly a 7.5 kW motor and confirm NPSHA > NPSHR.
```

For a gas, the machine is a compressor and the energy input follows the
compression path (isothermal or adiabatic); the same idea of overcoming a
pressure difference applies, but density changes with pressure.

```mermaid
graph LR
    TANK["Source tank"] --> SUCT["Suction line and NPSHA check"]
    SUCT --> PUMP["Pump adds head H"]
    PUMP --> DISCH["Discharge line friction"]
    DISCH --> DEST["Destination at higher elevation"]
    PUMP --> CURVE["Operating point on pump curve"]
```

Remember: size a pump from total head equals static lift plus friction,
convert to shaft power through efficiency, and always verify the suction
side will not cavitate.
