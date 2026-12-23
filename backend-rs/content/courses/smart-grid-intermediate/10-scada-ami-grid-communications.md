# SCADA, AMI & grid communications

The smart grid runs on data. Two layers carry it:

- **SCADA** (Supervisory Control and Data Acquisition) — the operations backbone.
  **RTUs** and **IEDs** in substations gather measurements and breaker status; a
  central **master** displays them and sends control commands. Protocols:
  **DNP3**, **Modbus**, and the substation standard **IEC 61850**.
- **AMI** (Advanced Metering Infrastructure) — the meter-to-utility network. Smart
  meters report usage and outages over **RF mesh**, cellular or power-line carrier
  to a head-end system, then to billing and analytics.

Latency requirements differ sharply: protection messages need **milliseconds**,
SCADA telemetry **seconds**, AMI reads **minutes to hours**. Designing the comms
network means matching each to the right medium.

Because these networks now reach control equipment, **cybersecurity** is
first-class: segmentation, encryption, and standards such as **IEC 62351** and
**NERC CIP**. A compromised SCADA link is no longer a data breach — it is a
controllable grid.

```mermaid
flowchart TB
  IED["substation IEDs / RTUs"] -->|"DNP3 / IEC 61850"| SCADA["SCADA master / control centre"]
  METER["smart meters"] -->|"RF mesh / cellular"| HEADEND["AMI head-end"]
  HEADEND --> MDM["meter data mgmt / billing"]
  SCADA --> OPS["operators + EMS / DMS"]
  MDM --> OPS
```

**Next:** test what you've learned.
