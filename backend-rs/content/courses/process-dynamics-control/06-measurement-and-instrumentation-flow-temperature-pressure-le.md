# Measurement and instrumentation

You cannot control what you cannot measure. A control loop is only as good
as its **sensor** (the measuring element) and **transmitter** (which
converts the measurement into a standard signal - historically **4-20 mA**,
increasingly digital fieldbus/HART). Sensor tag names follow the **ISA-5.1**
convention: `FT` flow transmitter, `TT` temperature, `PT` pressure, `LT`
level.

The four workhorse measurements:

- **Flow** - **orifice plate** with a differential-pressure transmitter is
  the classic; flow relates to the square root of the pressure drop.
  **Coriolis** meters measure true mass flow directly and very accurately;
  **magnetic** meters suit conductive liquids; **vortex** and **turbine**
  are also common.
- **Temperature** - **thermocouples** (rugged, wide range, based on the
  Seebeck effect) and **RTDs** such as the Pt100 (more accurate and stable,
  resistance rises with temperature). The sensor sits in a **thermowell**
  so it can be replaced without opening the process.
- **Pressure** - **capacitance** or **piezoresistive** transmitters;
  **differential-pressure (DP)** cells are the swiss-army knife, used for
  flow, level and filter monitoring too.
- **Level** - **DP** across the liquid head, **radar** and **guided-wave
  radar**, **ultrasonic**, and **capacitance** probes.

Two properties decide whether a measurement is fit for control: **accuracy**
(closeness to the true value) and **repeatability** (same reading for the
same condition). For control, repeatability often matters more than
absolute accuracy - a repeatable measurement can be trimmed.

The orifice-plate flow relationship shows why sensors need care:

```text
Q  =  Cd * A * sqrt( 2 * dP / rho )

Q   = volumetric flow rate
Cd  = discharge coefficient (orifice specific)
A   = orifice area
dP  = differential pressure across the plate
rho = fluid density

Because Q varies with sqrt(dP), halving the flow quarters the dP -
so a DP flow measurement loses resolution badly at low flow (turndown).
```

```mermaid
graph LR
    PROC["Process fluid"] --> SENSE["Sensor primary element"]
    SENSE --> TX["Transmitter 4 to 20 mA or digital"]
    TX --> CTRL["Controller in the DCS"]
    CTRL --> DISP["Display and historian"]
```

Remember: the transmitter turns a physical quantity into a standard signal
the controller can read - and the whole loop inherits that measurement's
accuracy, repeatability and lag.
