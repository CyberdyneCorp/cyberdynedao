# The ground segment and mission operations

A mission is not just the spacecraft. The **space segment** (the
satellite) is paired with a **ground segment** - the antennas, control
centres, and software on Earth that command the spacecraft and receive its
data. Operations split into two distinct streams.

- **Telemetry, Tracking and Command (TT&C)** - the housekeeping link.
  Downlink **telemetry** reports the satellite's health (battery, temper-
  ature, attitude, position); uplink **commands** tell it what to do (slew,
  image, adjust orbit). This runs over a low-rate, highly reliable link.
- **Payload data downlink** - the science stream: the actual imagery, sent
  at high data rate to ground stations during the few minutes the
  satellite is in view.

Because a LEO satellite passes over any one ground station only briefly,
operators use a **network of stations** (or relay satellites) and plan
**contact windows** - the intervals a station can see the spacecraft above
its horizon. A pass is short:

```text
Contact window (rough): a 700 km satellite is above ~10 deg elevation
for only about 8 to 12 minutes per overpass.

Data budget check - can one pass empty the recorder?
  onboard data collected per orbit = 500 Gbit
  downlink rate                    = 1.2 Gbit / s (X-band)
  contact time available           = 9 min = 540 s
  data downlinked per pass = 1.2 * 540 = 648 Gbit  > 500 Gbit  OK
```

The **flight dynamics** team maintains the orbit: over time atmospheric
drag lowers a LEO satellite, so periodic **station-keeping** burns raise
it back and keep the repeat cycle on schedule. The **mission planning**
system turns user requests into a conflict-free timeline of imaging,
downlink, and maneuver commands, respecting power, thermal, and memory
limits.

```mermaid
graph TD
    SAT["Spacecraft"] --> TTC["TTC health and commands"]
    SAT --> PAY["Payload data downlink"]
    TTC --> CTRL["Control centre"]
    PAY --> STN["Ground station network"]
    CTRL --> FD["Flight dynamics station keeping"]
    CTRL --> PLAN["Mission planning timeline"]
    STN --> ARCH["Data archive"]
```

Remember: the ground segment keeps the satellite healthy and on-orbit
(TT&C and flight dynamics) and captures its data during short contact
windows (payload downlink) - both are needed for a mission to work.
