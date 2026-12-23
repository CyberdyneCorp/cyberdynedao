# Power converters for renewable integration

Every modern renewable source talks to the grid through **power converters**.
Three building blocks recur:

- **DC-DC converter** (boost/buck) — steps a PV string's variable DC up to a
  fixed DC-bus voltage; this is where MPPT often lives.
- **Inverter (DC-AC)** — synthesises grid-frequency AC from the DC bus.
- **Rectifier (AC-DC)** — runs the other way (e.g. a wind PMSG's variable AC into
  DC), often as the first half of a **back-to-back** converter.

**PWM.** Inverters build a sine wave by **pulse-width modulation**: switching the
DC on and off thousands of times a second, wide pulses near the peak and narrow
ones near the zero-crossing. An **LC filter** averages those pulses into a clean
sinusoid. Higher switching frequency → smaller filter, but more switching loss.

A **back-to-back converter** chains a rectifier and an inverter across a shared
DC link — the universal interface for full-converter wind, battery storage and
EV chargers. It **decouples** the source from the grid: the source side can run
at any voltage/frequency while the grid side stays locked to 50/60 Hz.

A practical concern is **harmonics** — the switching leaves distortion on the AC
that grid codes limit (e.g. total harmonic distortion under a few percent). This
is why converters carry filters and why grid operators care so much about
inverter behaviour. The same converter ideas reappear unchanged inside an EV.

**Next:** the EV powertrain itself.
