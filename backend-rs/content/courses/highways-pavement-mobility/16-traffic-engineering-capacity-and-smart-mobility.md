# Traffic engineering, capacity and smart mobility

The road exists to move people. **Traffic engineering** studies the flow
itself, and **smart mobility** adds sensing and control to squeeze more
safe throughput from the same asphalt.

## The fundamental relationship

The three basic variables are **flow q** (vehicles per hour), **density k**
(vehicles per km) and **speed v** (km/h). They are tied by one identity:

```text
Fundamental relation of traffic flow:

        q = k x v      (flow = density x speed)

  - Empty road:   density low  -> free-flow speed, but little flow
  - Jammed road:  density high -> speed ~ 0, so flow ~ 0
  - Somewhere between lies the CAPACITY - the maximum flow

Example:  density k = 25 veh/km,  space-mean speed v = 80 km/h
          q = 25 x 80 = 2,000 veh/h per lane

Beyond a critical density, adding cars REDUCES flow -> congestion.
```

Plotting q against k gives the parabola-like **fundamental diagram**: flow
rises with density up to a **critical density**, peaks at **capacity**,
then falls into the congested regime.

## Capacity and level of service

The **Highway Capacity Manual (HCM)** rates a facility by **Level of
Service (LOS)** A to F - A is free flow, F is breakdown - based on a
measure of effectiveness (density on freeways, delay at signals). The
**volume-to-capacity (v/c) ratio** tells you how close you are to the edge.

## Smart mobility and ITS

**Intelligent Transportation Systems (ITS)** instrument the corridor:

- **Sensors** - inductive loops, radar, and **computer vision** cameras
  count and classify vehicles in real time.
- **Adaptive signal control** - signals retime themselves to actual demand
  instead of fixed plans.
- **Ramp metering and variable message signs** manage freeway inflow.
- **Connected and autonomous vehicles (V2X)**, and **ML models** predict
  congestion and feed it to travel-time and routing apps.
- **Digital twins** of the network let operators test control strategies
  before applying them, supporting sustainable, multimodal mobility.

```mermaid
graph TD
    SENSE["Sensors loops radar vision"] --> DATA["Real time flow data"]
    DATA --> DIAG["Fundamental diagram q equals k v"]
    DIAG --> LOS["Level of service and v over c"]
    DATA --> CONTROL["Adaptive signals and ramp metering"]
    CONTROL --> PREDICT["ML prediction and digital twin"]
    PREDICT --> FLOW["Safer smarter sustainable flow"]
```

Remember: flow equals density times speed with a capacity peak in between,
LOS grades how close you run to it, and ITS uses sensing, adaptive control
and prediction to move more people safely on the same road.
