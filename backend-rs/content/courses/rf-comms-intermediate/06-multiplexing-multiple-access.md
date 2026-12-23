# Multiplexing & multiple access

One physical medium - a fiber, a cable, the air - must usually carry **many**
signals or serve **many** users. **Multiplexing** combines signals; **multiple
access** lets many users share. They split the same resources: frequency, time,
code, or space.

```mermaid
flowchart LR
  U1["user 1"] --> MUX["multiplexer"]
  U2["user 2"] --> MUX
  U3["user 3"] --> MUX
  MUX --> CH["shared channel"]
  CH --> DEMUX["demultiplexer"]
  DEMUX --> O1["user 1"]
  DEMUX --> O2["user 2"]
  DEMUX --> O3["user 3"]
```

| Method | Splits by | Example |
|--------|-----------|---------|
| **FDM / FDMA** | frequency bands | radio/TV channels, 1G cellular |
| **TDM / TDMA** | time slots | 2G GSM, digital telephony trunks |
| **CDMA** | orthogonal codes | 3G cellular, GPS |
| **OFDM / OFDMA** | many narrow orthogonal subcarriers | Wi-Fi, LTE, 5G |
| **SDMA** | space (beams/antennas) | MIMO, massive MIMO |

## FDM: stack signals in frequency

Give each signal its own frequency band with **guard bands** between them. Slide
the channel spacing - too tight and the bands overlap and interfere:

```plot
{"title": "FDM: signals in separate frequency bands (slide spacing)", "xLabel": "frequency", "yLabel": "amplitude", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "controls": [{"name": "d", "range": [1.5, 4], "value": 3, "label": "channel spacing"}], "functions": [{"expr": "exp(-pow((x-2)*3, 2))", "label": "channel 1", "color": "#2563eb"}, {"expr": "exp(-pow((x-2-d)*3, 2))", "label": "channel 2", "color": "#dc2626"}]}
```

## TDM: take turns in time

Interleave users into repeating **time slots**. Each user gets the full bandwidth
but only part of the time. Tight synchronization is the catch.

## CDMA: everyone at once, separated by code

All users transmit in the same band at the same time, each multiplied by a unique
**spreading code**. Because the codes are (near-)orthogonal, a receiver
correlating with one user's code recovers it and treats the others as low-level
noise. This **spread spectrum** also resists jamming and interception - which is
why it began in the military and powers GPS.

```matlab
% TDMA: N users share a frame of duration Tframe
N = 8; Tframe = 1e-3;
slot = Tframe/N;                   % each user's slot length
```

```python
N, Tframe = 8, 1e-3
slot = Tframe/N                    # each user's time slot
```

> **Practical insight:** real systems mix these. LTE uses **OFDMA** (frequency +
> time tiles) plus **SDMA** via MIMO; Wi-Fi 6 added OFDMA so an access point can
> serve many devices in one transmission. OFDM gets its own Advanced lesson.

**Next:** detecting and fixing the errors noise causes - coding.
