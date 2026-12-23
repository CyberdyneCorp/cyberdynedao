# Water supply systems

A public **water supply system** takes water from a source and delivers it,
potable and pressurized, to every tap in a city. It is a chain of unit
operations, each sized for the population it serves.

The standard stages, in order:

- **Captation** - abstract raw water from a surface source (river, reservoir)
  or a groundwater well, screening out debris.
- **Adduction** - transmission mains carry raw water to the treatment plant,
  and treated water from the plant toward the city.
- **Treatment** - the **ETA** (Estacao de Tratamento de Agua) makes the raw
  water safe: coagulation, flocculation, sedimentation, filtration, and
  disinfection.
- **Reservation** - reservoirs store treated water to buffer demand peaks
  and provide fire and emergency reserve.
- **Distribution** - a pressurized pipe network delivers water to each
  connection.

Everything is sized from **demand**. The design flow starts from a per-capita
consumption **q** (liters per person per day), the population **P**, and peak
coefficients: **k1** for the maximum daily demand and **k2** for the maximum
hourly demand. Typical Brazilian values are q around 150 to 200 L/hab/day,
k1 = 1.2, k2 = 1.5.

```mermaid
graph LR
    SRC["Source river or well"] --> CAP["Captation and screening"]
    CAP --> ADD["Adduction main"]
    ADD --> ETA["Treatment plant"]
    ETA --> RES["Reservoir storage"]
    RES --> NET["Distribution network"]
    NET --> TAP["Consumer taps"]
```

**Worked example - design flows for a town.** Population P = 50000, per-capita
q = 160 L/hab/day, k1 = 1.2, k2 = 1.5.

```text
Average daily demand:
  Qavg = P * q / 86400
       = 50000 * 160 / 86400
       = 8,000,000 / 86400
       = 92.6 L/s

Maximum daily flow (sizes treatment and adduction):
  Qmax.day = k1 * Qavg = 1.2 * 92.6 = 111.1 L/s

Maximum hourly flow (sizes the distribution network):
  Qmax.hour = k1 * k2 * Qavg = 1.2 * 1.5 * 92.6 = 166.7 L/s
```

The rule: **treatment and mains are sized for the max-day flow; the
distribution network for the max-hour flow.** Get the demand right and every
downstream structure follows.
