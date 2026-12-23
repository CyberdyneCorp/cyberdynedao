# Applications, use cases & the throughline

Everything in this track shows up the moment you trace electricity from a power
plant to a phone charger. Here is where it all lands in the real world.

## Where each idea earns its keep

| Concept | Real-world application |
|---------|------------------------|
| Power factor & PF correction | factory capacitor banks, utility pf penalties, cutting line current |
| Three-phase | all industrial power, EV fast charging, data-center feeds |
| Per-unit & single-line | every planning, short-circuit, and stability study |
| Transmission at high voltage | 765 kV lines moving GW across continents with low loss |
| Transformers & tap changers | substations holding neighborhood voltage near 1.0 pu all day |
| Ybus & power flow | real-time EMS, contingency (N-1) analysis, market dispatch |
| Fault analysis | sizing breakers (e.g. 40 kA), setting relays, short-circuit studies |
| Protection & coordination | reclosers isolating a fault to one feeder, not a whole town |
| Reactive control | capacitor banks, SVC/STATCOM, avoiding voltage collapse |
| Swing equation & equal-area | why breakers must clear in 3-5 cycles; transient-stability studies |
| Load-frequency control | governor droop + AGC holding 50/60 Hz after a generator trips |
| Renewables & the duck curve | battery storage, curtailment, grid-code ride-through tests |
| HVDC & FACTS | undersea/long-haul links, asynchronous grid ties, flow control |
| Smart grid | smart meters, demand response, microgrids, PMU wide-area monitoring |

## A worked thread: surviving a generator trip

1. A 1 GW unit trips. **Power balance** breaks; **frequency** falls.
2. **Governor droop** on every machine picks up the deficit within seconds,
   arresting the dip; **AGC** restores exactly 60 Hz over minutes.
3. Meanwhile a line elsewhere overloads. **Power-flow / contingency** tools (run
   on **Ybus**) flag it; operators reroute, helped by **FACTS** flow control.
4. A fault on that line draws a huge current set by the bus **Thevenin
   impedance**; **protection** clears it in a few cycles - fast enough by the
   **equal-area** critical clearing time - so generators stay in **synchronism**.
5. Reactive reserves (capacitors, **STATCOMs**) hold voltage to avert **collapse**.
6. Smart **demand response** and **batteries** smooth the recovery; a **microgrid**
   campus that islanded reconnects once the grid is healthy.

```mermaid
flowchart LR
  TRIP["generator trips"] --> FREQ["frequency falls"]
  FREQ --> DROOP["droop + AGC restore Hz"]
  TRIP --> FLOW["power flow / contingency reroutes"]
  FLOW --> PROT["protection clears any fault fast"]
  PROT --> STAB["machines stay in synchronism"]
  STAB --> VOLT["reactive reserves hold voltage"]
  VOLT --> DR["DR + storage + microgrids recover"]
```

## The grand challenge: decarbonization

The grid is being rebuilt around **inverter-based** renewables. That means
falling **inertia** (faster frequency swings), the **duck curve** (steep ramps and
midday surplus), massive **storage**, **HVDC** to move remote wind/solar, and a
**smart**, communicating, resilient grid to coordinate millions of small devices.
Every classical concept here still applies - it is just being stretched and
re-engineered for a renewable, digital grid.

## The throughline

Generate AC, transform it up to move it efficiently, transform it down to use it,
keep **real and reactive power** balanced so **frequency and voltage** stay in
band, protect it from faults fast enough to stay **stable**, and now sense and
control all of it digitally. The hardware spans from a spinning turbine to a
silicon inverter; the laws - power balance, Kirchhoff, the swing equation - never
change. That is the power grid, end to end.

**Next:** the final check.
