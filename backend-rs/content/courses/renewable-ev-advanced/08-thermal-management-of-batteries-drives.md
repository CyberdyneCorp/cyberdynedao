# Thermal management of batteries & drives

Every percent of inefficiency becomes **heat**, and both cells and power
electronics have narrow happy temperature bands. Thermal management is what makes
performance, fast charging and long life possible at once.

**Why batteries care.** Lithium-ion likes ~15–35 °C. Too hot accelerates ageing
and risks **thermal runaway** (a self-feeding overheating chain); too cold cuts
power and forbids fast charging (lithium plating). Fast charging itself dumps a
lot of heat, so it depends on good cooling.

**Cooling methods**, roughly in order of capability:
- **Air cooling** — simple, cheap; struggles under fast charge or hard driving.
- **Liquid cooling** — a glycol loop through cold plates between cells; the modern
  default for performance EVs.
- **Immersion / refrigerant** — emerging for the highest power densities.

**Power electronics** (inverter, OBC) run hotter limits (~125–150 °C junction)
but produce intense, concentrated heat; they usually share a liquid loop with
their own cold plates.

**The system view.** A modern EV runs an integrated **thermal loop** — a heat
pump and valves that move heat between cabin, battery and drive. It can **pre-
condition** the pack (warm it before a winter fast-charge, cool it before a
summer one) to hit full charging power safely. Good thermal design is *why* one
EV fast-charges in 18 minutes and another throttles to a crawl — the same cells,
different cooling.

**Next:** put it all together in a design case study.
