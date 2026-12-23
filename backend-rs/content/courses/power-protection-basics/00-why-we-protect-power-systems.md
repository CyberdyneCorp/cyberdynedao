# Why we protect power systems

A power system carries enormous energy. When insulation breaks down or a
conductor touches ground, a **fault** lets that energy pour into the wrong place.
Protection exists to **detect** the fault and **disconnect** only the faulted
part, as fast as possible, for four reasons:

- **Safety** — fault currents and arcs are lethal to people nearby.
- **Equipment** — fault current of tens of kiloamps melts conductors and explodes
  transformers within cycles.
- **Stability** — a fault left on the system drags voltage down and can make
  generators lose synchronism, cascading into a blackout.
- **Service continuity** — clearing *only* the faulted zone keeps the rest of the
  grid energised.

The job of a **protective relay** is to measure currents and voltages, decide
"fault or no fault", and command a **circuit breaker** to open. The two
competing goals are **speed** (clear fast to limit damage) and **selectivity**
(trip only the right breaker). The whole subject is the art of balancing them.

A protection scheme is judged on five qualities: **reliability** (it operates
when it should), **selectivity** (it isolates only the fault), **speed**,
**sensitivity** (it sees small faults) and **security** (it does *not* trip on
load or external faults).

**Next:** the kinds of faults a relay must recognise.
