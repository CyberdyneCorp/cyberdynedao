# What radar is & the radar block diagram

**Radar** (RAdio Detection And Ranging) transmits a radio wave, listens for the
echo bounced off a target, and uses the echo to find the target's **range**,
**angle** and **velocity**. The same physics — send a wave, time the echo —
powers weather radar, air-traffic control, automotive sensors and spaceborne
imaging.

A monostatic radar (transmitter and receiver share one antenna) is built from a
small set of blocks:

```mermaid
flowchart LR
    WG[Waveform generator] --> TX[Transmitter / power amp]
    TX --> DUP[Duplexer / circulator]
    DUP --> ANT[Antenna]
    ANT -. echo .-> DUP
    DUP --> LNA[Low-noise amplifier]
    LNA --> MIX[Mixer / downconverter]
    MIX --> ADC[ADC]
    ADC --> SP[Signal processor]
    SP --> DISP[Detection / display]
    LO[Local oscillator] --> MIX
    LO --> WG
```

The **duplexer** switches the antenna between transmit and receive so one
antenna does both jobs. The **local oscillator** provides a coherent phase
reference shared by transmit and receive — the key to measuring Doppler later.

Three measurements fall out of one echo:

- **Range** $R$ from the round-trip time delay $\tau$: $R = c\tau/2$.
- **Angle** from where the antenna beam is pointing when the echo returns.
- **Velocity** from the Doppler shift of the echo (Intermediate course).

**Next:** how strong that returning echo actually is — the range equation.
