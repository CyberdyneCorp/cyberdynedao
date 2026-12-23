# The smart grid: metering, demand response & microgrids

The traditional grid pushes power one way, from big plants to passive consumers.
The **smart grid** adds sensing, communication, and control everywhere - turning
the grid into a two-way, responsive, self-healing network.

## Metering and sensing

**Smart meters** (AMI - advanced metering infrastructure) report consumption in
near real time instead of once a month, enabling time-of-use pricing and instant
outage detection. On the transmission side, **PMUs** (phasor measurement units)
sample voltage/current phasors GPS-synchronized 30-60 times a second, giving
operators a live, wide-area picture (a **WAMS**) to catch instabilities early.

## Demand response

Instead of only matching generation to demand, the smart grid also flexes
**demand** to match supply. Utilities signal price or curtailment, and smart
thermostats, water heaters, EV chargers, and industrial loads shift consumption
to cheap/abundant hours. Slide the demand-response participation and watch the
evening peak shave down:

```plot
{"title": "Demand response shaves and shifts the evening peak (slide DR level)", "xLabel": "hour of day", "yLabel": "load (GW)", "xRange": [0, 24], "yRange": [0, 30], "grid": true, "controls": [{"name": "dr", "range": [0, 6], "value": 3, "label": "demand-response shift (GW)"}], "functions": [{"expr": "18 + 8*exp(-((x-19)^2)/6) - dr*exp(-((x-19)^2)/6) + dr*0.5*exp(-((x-3)^2)/8)", "label": "shaped load"}]}
```

## Microgrids and resiliency

A **microgrid** is a local cluster of generation, storage, and load that can run
connected to the main grid **or** disconnect and run as an **island** during an
outage. Hospitals, military bases, and campuses use them to stay powered through
blackouts. Combined with distributed solar, batteries, and EVs (which can feed
back via **vehicle-to-grid**), the grid becomes a resilient web of many small
sources rather than a few big ones.

```mermaid
stateDiagram-v2
  [*] --> GridConnected
  GridConnected --> Islanded: main grid fault detected
  Islanded --> GridConnected: grid restored, resynchronize
  Islanded --> [*]: orderly shutdown if reserves exhausted
```

## Cyber-resiliency

A communicating grid is a hackable grid. Smart-grid security (encryption,
segmentation, anomaly detection) is now core to reliability - the 2015 Ukraine
grid cyberattack switched off substations remotely and is the textbook warning.

## Real-world example

During wildfire shutoffs and storms, **microgrids** keep critical facilities lit
while the main grid is down. Utilities run **demand-response** programs that pay
customers to curtail during peaks, deferring billions in new plant construction.
PMU-based **WAMS** let operators see inter-area oscillations live and act before
they grow into a blackout.

```matlab
peak_no_dr = 18 + 8;               % evening peak without DR (GW)
dr = 3; peak_with_dr = peak_no_dr - dr;   % peak shaved by demand response
```

```python
peak_no_dr = 18 + 8                # evening peak without DR (GW)
dr = 3; peak_with_dr = peak_no_dr - dr    # peak shaved by demand response
```

**Next:** simulate the swing equation and droop control yourself.
