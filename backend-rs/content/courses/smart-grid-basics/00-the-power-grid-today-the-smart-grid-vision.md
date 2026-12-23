# The power grid today & the smart-grid vision

Electricity flows through a chain: **generation → transmission → distribution →
loads**.

- **Generation** — power plants and renewables produce bulk energy, stepped up to
  high voltage by transformers.
- **Transmission** — high-voltage (hundreds of kV) lines move power long distances
  with low loss (loss $\propto I^2R$, so high voltage means low current).
- **Distribution** — substations step voltage down (e.g. to 11 kV then 400/230 V)
  and feed neighbourhoods.
- **Loads** — homes, factories and EV chargers consume it.

```mermaid
flowchart LR
  GEN["generation"] --> SU["step-up xfmr"] --> TX["transmission (HV)"]
  TX --> SUB["substation"] --> DIST["distribution"]
  DIST --> LOAD["loads"]
  PV["rooftop solar / DER"] --> DIST
  LOAD -. "two-way data + power" .-> DIST
```

The **smart grid** adds a digital layer on top of this: sensors, two-way
communication, smart meters and control. Power and information now flow *both
ways* — rooftop solar feeds back, meters report by the second, and the grid
self-heals around faults. The old grid was one-directional and dumb; the smart
grid is observable and controllable.

**Next:** what "good quality" power actually means.
