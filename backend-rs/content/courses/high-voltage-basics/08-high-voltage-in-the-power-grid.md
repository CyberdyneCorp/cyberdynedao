# High voltage in the power grid

The grid is a hierarchy of voltage levels, each chosen to trade line losses
against the cost of insulation, towers and right-of-way. Rough conventions:

- **HV** — about $33$ to $230\,\text{kV}$ (sub-transmission and shorter
  transmission).
- **EHV** (extra-high voltage) — $345$, $400$, $500$, $765\,\text{kV}$ for bulk
  long-distance transmission.
- **UHV** (ultra-high voltage) — $1000\,\text{kV}$ AC and $\pm 800\,\text{kV}$+
  DC, used for very long, very high-power corridors.

Higher levels carry more power per line and lose less, but cost more to insulate
and need wider corridors — so each link in the chain steps the voltage to suit
its job:

```mermaid
flowchart LR
  G["generation 11–25 kV"] --> SU["step-up"]
  SU --> EHV["EHV transmission 400–765 kV"]
  EHV --> S1["transmission substation"]
  S1 --> HV["HV sub-transmission 110–132 kV"]
  HV --> S2["distribution substation"]
  S2 --> MV["MV distribution 11–33 kV"]
  MV --> LV["LV supply 230/400 V"]
```

Above roughly $345\,\text{kV}$, **corona** (partial ionisation of air at the
conductor surface) causes audible noise, radio interference and loss, so EHV
lines use **bundled conductors** to lower the surface field. Long links also
increasingly use **HVDC**, which avoids AC's reactive charging current over
distance (Advanced track).

**Next:** keeping all of this away from people.
