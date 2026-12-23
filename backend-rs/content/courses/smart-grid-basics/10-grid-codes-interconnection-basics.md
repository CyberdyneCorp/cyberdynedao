# Grid codes & interconnection basics

A **grid code** is the rulebook every connected device — generator, wind farm,
solar inverter, large load — must obey so the shared grid stays stable. It is a
contract for behaviour, not just a wiring standard.

Typical requirements:

- **Voltage and frequency ranges** — stay connected while voltage and frequency
  stay within a band (e.g. 49.5–50.5 Hz), and trip outside it.
- **Ride-through** — during a fault, generators must *not* disconnect
  instantly (**fault ride-through / LVRT**); a mass disconnect would collapse the
  grid.
- **Reactive-power support** — sources must supply or absorb $Q$ on demand to help
  regulate voltage.
- **Power quality limits** — harmonic injection and flicker caps (IEEE 519,
  IEC 61000).

**Interconnection** is the process of getting approved to connect: a study checks
your fault contribution, voltage impact and protection coordination. For rooftop
solar this is governed by standards such as **IEEE 1547**, which now *requires*
smart inverters to ride through disturbances and provide grid support rather than
simply tripping off.

Grid codes are why a million rooftop inverters can coexist without destabilising
the system — they all play by the same rules.

**Next:** test what you've learned.
