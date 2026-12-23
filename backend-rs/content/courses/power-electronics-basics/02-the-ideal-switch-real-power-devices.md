# The ideal switch & real power devices

Power electronics begins with the **ideal switch**: zero voltage drop when on,
zero current when off, and instantaneous switching - so **zero loss**. Real
devices approximate it, and the gap is where losses (and engineering) live.

## The device family

| Device | Controlled by | Speed | Sweet spot |
|--------|---------------|-------|------------|
| **Diode** | uncontrolled (passive) | fast | rectifiers, freewheeling |
| **MOSFET** | gate **voltage** | very fast | low-medium voltage, high frequency |
| **IGBT** | gate **voltage** | medium | high voltage/current (motor drives, EV) |
| **Thyristor / SCR** | gate **pulse** (latches on) | slow | very high power AC (grid, rail) |
| **GaN / SiC** | gate voltage | fastest | high efficiency, high frequency |

```mermaid
flowchart LR
  LOWV["low V, high f"] --> GAN["GaN / Si MOSFET"]
  MIDV["high V & I"] --> IGBT["IGBT"]
  HIGHV["very high power AC"] --> SCR["thyristor / SCR"]
```

## Two kinds of loss

- **Conduction loss** - the device isn't a perfect short when on: a MOSFET has
  $R_{DS(on)}$ (loss $= I^2 R_{DS(on)}$), an IGBT/diode a forward voltage
  $V_{CE(sat)}$/$V_F$ (loss $= V \cdot I$).
- **Switching loss** - during the brief on/off transition, voltage and current
  overlap, dissipating energy **each switching cycle**, so it grows with
  switching frequency $f_{sw}$.

Pushing $f_{sw}$ up shrinks the inductor and capacitor (good) but raises
switching loss (bad) - the central trade-off, and exactly what wide-bandgap
devices improve.

## Safe operating area & gate drive

A device must stay within its **Safe Operating Area** (voltage, current,
temperature, time) or it fails. And a switch is only as good as its **gate
driver** - the circuit that charges/discharges the gate fast enough to switch
cleanly. Slow gate drive = long transitions = switching loss and heat.

> **Practical insight:** match the device to the job - MOSFET/GaN for
> low-voltage high-frequency (chargers, point-of-load), IGBT for
> high-power/medium-frequency (EV traction, industrial drives), thyristors for
> the very highest power AC. Always design the gate drive deliberately.

**Next:** the control knob of every converter - PWM.
