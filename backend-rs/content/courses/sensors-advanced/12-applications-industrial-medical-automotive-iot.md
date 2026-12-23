# Applications: industrial, medical, automotive & IoT

Everything in this track - sensors, conditioning, DAQ, fusion, calibration,
precision - comes together in real systems. This closing lesson walks four
domains and shows which ideas matter where.

## Industrial and process control

Factories and plants run on measurement. Temperature (RTDs, thermocouples),
pressure (MEMS, bridge transducers), flow, level, and vibration sensors feed
**PLCs and SCADA** systems. Key concerns: **4-20 mA current loops** (noise-immune
analog transmission over long cables), galvanic **isolation**, ruggedness, and
**predictive maintenance** - fusing vibration + temperature to predict a bearing
failure before it happens.

```mermaid
flowchart LR
  T["temp / pressure / vibration"] --> XMIT["4-20 mA transmitter"]
  XMIT --> PLC["PLC"]
  PLC --> SCADA["SCADA + analytics"]
  SCADA --> MAINT["predictive maintenance"]
```

## Medical instrumentation

Biopotentials are tiny and the patient is a noisy, safety-critical environment.

- **ECG/EEG** - microvolt signals: **instrumentation amplifiers** with very high
  CMRR, driven-right-leg guarding, and isolation for patient safety.
- **Pulse oximetry** - an optical sensor with **lock-in style** modulated LEDs to
  reject ambient light.
- **Infusion and ventilation** - precision flow/pressure with redundant sensors
  and rigorous **calibration/traceability**.

Every precision and noise technique in this course shows up here, because the
signal is small and the stakes are high.

## Automotive

A modern car has **hundreds of sensors**: MEMS accelerometers and gyros (airbags,
stability control, the **IMU** for navigation dead-reckoning), Hall sensors
(wheel speed, throttle position), pressure (tire, manifold, brake), oxygen
(lambda) sensors, and a sensor-fusion stack (camera + radar + lidar + IMU) for
ADAS and self-driving. The bus tying them together is **CAN**; the watchwords are
**reliability, temperature range, and functional safety** (ISO 26262).

The cost of skipping fusion is concrete - a single sensor's error vs the fused
estimate's much smaller error:

```plot
{"title": "Why fuse: single-sensor error vs fused error (slide sensor count)", "xLabel": "measurement run", "yLabel": "position error (m)", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "controls": [{"name": "Nsens", "range": [1, 9], "value": 4, "label": "sensors fused"}], "functions": [{"expr": "3", "label": "single sensor error", "color": "#dc2626"}, {"expr": "3/sqrt(Nsens)", "label": "fused error ~ 1/sqrt(N)", "color": "#16a34a"}]}
```

## IoT and consumer

Smart homes, wearables, and environmental monitoring put low-cost sensors
everywhere, constrained by **energy and connectivity**. A fitness band fuses a
MEMS IMU with optical heart-rate; a smart thermostat fuses temperature, humidity,
and occupancy. The engineering is **duty-cycled low-power** acquisition, on-device
filtering to cut data volume, and cloud aggregation.

## The throughline

Sense the physical quantity, **condition** it (amplify, filter, level-shift),
**digitize** it without aliasing, **filter and fuse** it, **calibrate and
compensate** for the real world, and deliver a number you can **trust and trace**.
The sensors change across industrial, medical, automotive, and IoT domains - but
the measurement chain, and the discipline that makes its numbers trustworthy,
never does.

**Next:** the final check.
