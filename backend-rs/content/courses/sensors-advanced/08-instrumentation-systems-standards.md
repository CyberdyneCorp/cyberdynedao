# Instrumentation systems & standards

A single sensor is a hobby project; a **system** of thousands of sensors running
a factory, a hospital, or a city is engineering. This lesson is about the
architectures and standards that scale measurement up.

## DAQ systems

A **DAQ** (data acquisition) system bundles signal conditioning, multiplexing,
ADCs, and a host interface (USB, Ethernet, PCIe). Bench and lab DAQ hardware
(National Instruments, etc.) is programmed in **LabVIEW**, MATLAB's Data
Acquisition Toolbox, or Python (`nidaqmx`, `pyvisa`). Key system choices:
channel count, per-channel rate, simultaneous vs multiplexed sampling, and
isolation.

## SCADA and industrial control

**SCADA** (Supervisory Control And Data Acquisition) is how industrial plants
monitor and control distributed processes - pipelines, power grids, water
treatment. Sensors feed **PLCs** (programmable logic controllers) and **RTUs**
(remote terminal units), which report to a central supervisory system over
industrial protocols (Modbus, PROFIBUS, OPC-UA).

```mermaid
flowchart TB
  S["field sensors"] --> PLC["PLC / RTU"]
  PLC --> SCADA["SCADA supervisory system"]
  SCADA --> HMI["operator HMI"]
  SCADA --> HIST["data historian"]
```

## IoT sensing

The **Internet of Things** pushes sensing to the network edge: low-power
microcontrollers with wireless links (Wi-Fi, BLE, LoRa, cellular NB-IoT) stream
sensor data to the cloud. The defining constraint is **energy** - a battery
sensor must sleep most of the time and wake briefly to measure and transmit.
**Duty cycling** is everything; lower duty cycle means longer battery life:

```plot
{"title": "IoT battery life vs duty cycle (slide sleep current)", "xLabel": "duty cycle (percent active)", "yLabel": "relative battery life", "xRange": [0.1, 10], "yRange": [0, 11], "grid": true, "controls": [{"name": "isleep", "range": [0.01, 0.2], "value": 0.05, "label": "sleep current (relative)"}], "functions": [{"expr": "1/(x/100 + isleep)", "label": "battery life"}]}
```

## Standards keep it trustworthy

- **SI units and traceability** (from Basics) underpin every credible reading.
- **Calibration standards** (ISO 17025 labs) certify instruments.
- **Communication standards** (IEEE 1451 smart transducers, OPC-UA, MQTT for IoT)
  let heterogeneous devices interoperate.
- **Safety/EMC standards** govern medical and industrial measurement.

```matlab
duty = 0.02; i_active = 50e-3; i_sleep = 5e-6;
i_avg = duty*i_active + (1-duty)*i_sleep;   % average current
life_h = 2000e-3 / i_avg;                   % 2000 mAh battery, hours
```

```python
duty, i_active, i_sleep = 0.02, 50e-3, 5e-6
i_avg = duty*i_active + (1-duty)*i_sleep    # average current
life_h = 2.0 / i_avg                        # 2000 mAh battery, hours
```

> **Practical insight:** at system scale the hard problems shift from the single
> measurement to **reliability, synchronization, data volume, and standards
> compliance**. A perfect sensor reading nobody can timestamp, trust, or
> interoperate with is worthless.

**Next:** estimate a state by fusing two sensors yourself.
