# Piping and pump sizing

Equipment is connected by **pipe**, and fluid is moved through it by
**pumps**. Two coupled sizing jobs: choose a pipe diameter, then choose a
pump that overcomes the resulting resistance at the required flow.

**Line sizing** trades capital against operating cost. A small pipe is
cheap to buy but has high velocity, high pressure drop and high pumping
power; a large pipe is the reverse. In practice engineers size to
**economic velocity** ranges (roughly 1-3 m/s for pumped liquids) and
check the pressure drop with the **Darcy-Weisbach** equation:

```text
Pressure drop in a pipe (Darcy-Weisbach):

    dP = f * (L / D) * (rho * v^2 / 2)

  f = Darcy friction factor (from Reynolds number Re and roughness,
      via the Moody chart or the Colebrook equation)
  L = length, D = inside diameter, v = velocity, rho = density

  Re = rho * v * D / mu   decides laminar (Re < 2300) vs turbulent
```

Piping itself is designed to **ASME B31.3** (process piping): wall
thickness from internal pressure, plus flanges, fittings and stress from
thermal expansion.

**Pump sizing** needs the flow rate and the **total head** the pump must
add. Head, not pressure, is the natural unit because it is
fluid-independent:

```text
Pump head from the energy balance (per unit weight):

    H = (P2 - P1)/(rho*g) + (z2 - z1) + (v2^2 - v1^2)/(2g) + h_f

      static pressure + static lift + velocity + friction (h_f from dP above)

Hydraulic power:   P_hyd = rho * g * Q * H
Shaft power:       P_shaft = P_hyd / eta_pump

Worked example:
  Q = 0.02 m3/s (72 m3/h) water, total head H = 45 m, eta = 0.70
  P_hyd  = 1000 * 9.81 * 0.02 * 45 = 8829 W = 8.8 kW
  P_shaft = 8.8 / 0.70 = 12.6 kW  -> select a 15 kW motor
```

Two more checks decide a workable pump:

- **Operating point** - a centrifugal pump follows a **head-vs-flow
  curve**; it runs where that curve crosses the **system curve** (static
  head plus friction that rises with flow squared). Size for that crossing.
- **NPSH** - the pump needs enough **Net Positive Suction Head available**
  over what it **requires**, or the liquid flashes at the impeller eye and
  the pump **cavitates**. Keep NPSHa > NPSHr with margin.

```mermaid
graph LR
    FLOW["Required flow rate"] --> DIA["Size pipe to economic velocity"]
    DIA --> DP["Friction from Darcy-Weisbach"]
    DP --> HEAD["Total head static plus friction"]
    HEAD --> OP["Operating point pump curve meets system curve"]
    OP --> POWER["Shaft power and motor selection"]
    OP --> NPSH["Check NPSHa greater than NPSHr"]
```

Remember: size the pipe for economic velocity, add up the head the pump
must deliver, place the operating point where the curves cross, and guard
against cavitation with NPSH margin.
