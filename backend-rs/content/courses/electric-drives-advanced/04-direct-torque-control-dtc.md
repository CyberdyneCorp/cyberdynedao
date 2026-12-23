# Direct torque control (DTC)

**Direct torque control** takes a different route from FOC: instead of regulating
currents through PI loops and PWM, it controls **torque** and **stator flux**
*directly*, by choosing inverter switching states from a lookup table.

The idea:

1. **Estimate** stator flux magnitude $|\lambda_s|$ and electromagnetic torque
   $\tau$ from measured voltages and currents.
2. Compare each to its reference using **hysteresis comparators** (a band, not a
   PI).
3. Knowing the flux sector and the two error signs, a **switching table** picks
   the voltage vector that simultaneously nudges flux and torque back inside their
   bands.

$$\tau \propto |\lambda_s|\,|\lambda_r|\,\sin\delta,$$

so accelerating the stator flux vector ahead of the rotor flux increases the load
angle $\delta$ and thus torque almost instantly.

DTC vs FOC:

| | FOC | DTC |
|---|-----|-----|
| Inner control | current PI + PWM | hysteresis + switching table |
| Coordinate transforms | yes (Park) | no (stays in αβ) |
| Torque response | very fast | fastest |
| Switching frequency | fixed | variable |
| Torque ripple | low | higher |

DTC gives the **fastest possible torque response** and needs no rotor-position
sensor for the basic scheme, but its variable switching frequency and higher
torque/flux ripple are the price. It is widely used in high-power traction and
industrial drives where raw torque dynamics matter most.

**Next:** running a drive with no shaft sensor at all.
