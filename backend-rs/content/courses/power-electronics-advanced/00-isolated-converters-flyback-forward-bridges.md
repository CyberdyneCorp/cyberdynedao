# Isolated converters: flyback, forward & bridges

Many supplies must **galvanically isolate** input from output - for safety
(mains to your laptop) or to make multiple/negative rails. A **transformer**
provides the isolation *and* an extra voltage-scaling knob (the turns ratio
$n$), and switching it at high frequency keeps it tiny.

| Topology | Power range | How it works |
|----------|-------------|--------------|
| **Flyback** | < ~100 W | transformer **stores** energy when on, releases when off (chargers, standby) |
| **Forward** | ~100-500 W | transformer transfers energy directly while on |
| **Half-bridge / Full-bridge** | ~500 W-kW+ | two/four switches drive the transformer both ways (server PSUs, EV chargers) |
| **Push-pull** | medium | two switches alternate halves of the primary |

```mermaid
flowchart LR
  VIN["Vin"] --> SW["switch(es) (PWM)"]
  SW --> XFMR["HF transformer (isolation + ratio n)"]
  XFMR --> RECT["secondary rectifier"]
  RECT --> COUT["Cout"] --> VOUT["isolated Vout"]
```

The **flyback** is the star of low-power isolated supplies (every phone charger):
one switch, one magnetic component acting as coupled inductors, and dirt-cheap.
Its output (in DCM) is set by duty cycle, turns ratio, and load. Bridges take
over at higher power where a flyback's peak currents become impractical.

$$V_{out} \approx n\,\frac{D}{1-D}\,V_{in} \quad (\text{flyback, CCM}).$$

```matlab
n = 0.25; D = 0.4; Vin = 325;     % off-line flyback (rectified mains)
Vout = n*D/(1-D)*Vin;             % isolated output
```

```python
n, D, Vin = 0.25, 0.4, 325        # off-line flyback
Vout = n*D/(1-D)*Vin              # isolated output
```

> **Practical insight:** isolation is often a safety **requirement**, not a
> choice. Flyback for cheap low power, bridges for high power; and the
> transformer's leakage inductance always bites (snubbers, clamps) - which
> motivates the next topic, resonant converters.

**Next:** switching with (almost) no loss - resonant converters.
