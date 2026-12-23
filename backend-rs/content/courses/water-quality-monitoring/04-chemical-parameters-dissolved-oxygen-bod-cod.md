# Chemical parameters - dissolved oxygen, BOD, COD

The chemistry that decides whether aquatic life survives centers on
**oxygen** and the demand placed on it by organic pollution.

**Dissolved Oxygen (DO)** is the oxygen actually available to fish and
aerobic microbes, in mg/L. It falls as temperature rises and as microbes
consume oxygen to break down waste. Below roughly **4-5 mg/L** many
species suffer; near zero the water is **anoxic** and only foul anaerobic
processes remain.

**Biochemical Oxygen Demand (BOD)** measures how much oxygen microbes need
to break down the **biodegradable** organic matter in a sample. The
standard test, **BOD5**, incubates a sample in the dark at 20 C for 5 days
and measures the oxygen consumed:

```text
BOD5 (mg/L) = (DO_initial - DO_final) * dilution_factor

  dilution_factor = total bottle volume / sample volume

Worked example:
  DO_initial   = 8.2 mg/L
  DO_final     = 3.4 mg/L
  sample       = 30 mL in a 300 mL bottle -> DF = 300/30 = 10
  BOD5 = (8.2 - 3.4) * 10 = 4.8 * 10 = 48 mg/L
```

**Chemical Oxygen Demand (COD)** uses a strong oxidant (dichromate) to
burn **all** oxidizable matter - biodegradable or not - in a couple of
hours. COD is always >= BOD, and the **BOD/COD ratio** tells you how
treatable a wastewater is: a ratio above ~0.5 means readily biodegradable
(good for biological treatment); a low ratio points to persistent or toxic
matter needing chemical or physical treatment.

The link between oxygen demand and river health is captured by the
classic **Streeter-Phelps** oxygen-sag model: a discharge drives DO down
as BOD is exerted, then reaeration from the atmosphere pulls it back up,
tracing a sag curve downstream.

```mermaid
graph LR
    WASTE["Organic discharge"] --> BOD["BOD exerted by microbes"]
    BOD --> DROP["Dissolved oxygen drops"]
    DROP --> SAG["Oxygen sag minimum"]
    ATM["Atmospheric reaeration"] --> RECOVER["Oxygen recovers downstream"]
    SAG --> RECOVER
```

Remember: DO is the resource, BOD is the biodegradable demand on it, COD
is the total chemical demand, and the sag curve links a discharge to the
oxygen a river can offer life.
