# Rectifiers: AC to DC

The first conversion in most mains-powered systems is **AC -> DC**:
**rectification**, done with diodes (uncontrolled) or thyristors (controlled,
Intermediate course).

## Topologies

| Rectifier | Diodes | Ripple frequency | Notes |
|-----------|--------|------------------|-------|
| Half-wave | 1 | $f_{line}$ | wastes half the cycle |
| Full-wave (center-tap) | 2 | $2 f_{line}$ | needs a tapped transformer |
| **Bridge** | 4 | $2 f_{line}$ | the standard single-phase rectifier |
| **Three-phase bridge** | 6 | $6 f_{line}$ | high power, low ripple |

A reservoir capacitor smooths the rectified output; full-wave doubles the ripple
frequency, so a smaller cap suffices for the same ripple
($V_{ripple} \approx I_{load}/(f_{ripple} C)$).

```mermaid
flowchart LR
  AC["3-phase AC"] --> BR["6-diode bridge"] --> CAP["DC bus capacitor"] --> DC["DC bus"]
```

## At power, details matter

- **Diode selection** - average/RMS current, peak reverse voltage, and surge
  (the inrush spike charging the cap at power-on) all size the diodes.
- **Power factor** - a cap-input rectifier draws current in narrow spikes at the
  voltage peaks, giving a poor **power factor** and harmonic current the grid
  dislikes. High-power supplies add **power-factor correction** (PFC, an active
  boost stage - Advanced course) to draw a clean sinusoidal current.
- **Three-phase** rectifiers dominate above a few kW: six pulses per cycle means
  inherently low ripple before any filtering.

```matlab
Vline_rms = 230; Vpk = Vline_rms*sqrt(2);   % ~325 V peak
Vdc_bridge = 2*Vpk/pi;                       % avg of full-wave (no cap)
```

```python
import numpy as np
Vline_rms = 230; Vpk = Vline_rms*np.sqrt(2)  # ~325 V peak
Vdc_bridge = 2*Vpk/np.pi                      # avg of full-wave (no cap)
```

> **Practical insight:** the humble bridge rectifier is the front end of most
> offline supplies, but its peaky current draw is why anything substantial needs
> PFC. Above a few kW, go three-phase.

**Next:** the canonical switching converter - the buck.
