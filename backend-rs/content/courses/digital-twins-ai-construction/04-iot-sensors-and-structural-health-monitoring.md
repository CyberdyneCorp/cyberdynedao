# IoT sensors and structural health monitoring

If a digital twin is the brain, **IoT sensors** are the nervous system.
**Structural Health Monitoring (SHM)** instruments a real structure so
its behaviour can be observed continuously, instead of relying only on
periodic manual inspection.

Common sensor types in civil SHM:

- **Strain gauges** - measure local strain in a member; convert to stress
  through the material modulus.
- **Accelerometers** - capture vibration; the structure's **natural
  frequencies** shift when stiffness changes (damage, loosening).
- **Inclinometers and tiltmeters** - measure rotation of piers, walls,
  slopes.
- **Displacement and crack sensors (LVDTs, crackmeters)** - track movement
  and crack width over time.
- **Temperature and corrosion sensors** - environment and reinforcement
  condition, both major drivers of deterioration.

Sensors are typically low-power devices reporting over a wireless network
(LoRaWAN, NB-IoT) to a gateway, which forwards to the platform. The
**edge** near the sensor often does first-pass filtering and threshold
checks so the network is not flooded with raw data.

```mermaid
graph LR
    S1["Strain gauge"] --> GW["Edge gateway"]
    S2["Accelerometer"] --> GW
    S3["Inclinometer"] --> GW
    GW -->|"filtered readings"| PLAT["Monitoring platform"]
    PLAT --> TWIN["Digital twin"]
    PLAT --> ALERT["Threshold alert"]
```

A worked strain-to-stress conversion - the everyday calculation behind a
gauge reading, using Hooke's law in the elastic range:

```text
Hooke's law:  sigma = E * epsilon

Given:
  epsilon = 150 microstrain = 150e-6   (strain gauge reading)
  E       = 200 GPa = 200e9 Pa         (structural steel)

sigma = 200e9 * 150e-6 = 30e6 Pa = 30 MPa

Compare against the allowable stress for the member. A steadily
rising epsilon under the same load points to a stiffness problem.
```

A key SHM idea is the **baseline**: you record how the healthy structure
behaves (its natural frequencies, its strain under known loads), then
watch for **deviation** from that baseline. Damage rarely announces
itself as a single dramatic reading - it shows up as a slow drift or a
frequency shift against the baseline.

Remember: SHM turns "inspect every two years and hope" into "observe
continuously and act on deviation from a known-good baseline."
