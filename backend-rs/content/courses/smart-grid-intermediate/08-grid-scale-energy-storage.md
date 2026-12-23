# Grid-scale energy storage

Storage decouples *when* energy is generated from *when* it is used — essential as
variable renewables grow. The main technologies and their niches:

- **Pumped hydro** — water pumped uphill, released through turbines. ~80%
  round-trip efficiency, GWh scale, the dominant bulk store, but geography-limited.
- **Lithium-ion batteries** — fast (millisecond) response, ~90% efficiency, modular.
  Now the default for grid frequency regulation and 1–4 h shifting.
- **Flow batteries** — decouple power (stack) from energy (tanks); good for long
  duration.
- **Flywheels / supercapacitors** — very fast, high cycle life, seconds–minutes,
  for frequency support and ride-through.

Storage provides stacked services: **energy arbitrage** (charge cheap/midday solar,
discharge at the evening peak), **frequency regulation**, **ramp smoothing** for
wind/solar, and **black-start**. A battery's value is in how many of these it can
stack.

The key metrics are **power** (MW — how fast) versus **energy** (MWh — how long),
and **round-trip efficiency**. A 100 MW / 400 MWh battery delivers 100 MW for
4 hours — sizing it is a load-curve problem.

**Next:** the nervous system tying it together — SCADA, AMI and communications.
