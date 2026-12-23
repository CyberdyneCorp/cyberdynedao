# Clutter, noise & the radar equation with losses

The clean range equation assumed an empty world. Reality adds three corruptions.

**Receiver noise.** Thermal noise of power $N = k T_s B$ sets the noise floor; the
**noise figure** measures how much the receiver degrades SNR beyond the ideal.

**System losses.** A loss factor $L > 1$ collects atmospheric attenuation,
waveguide and radome losses, beam-shape and integration losses, and signal-
processing imperfections. Folded in, the SNR per pulse is

$$\text{SNR} = \frac{P_t\,G^2\,\lambda^2\,\sigma}{(4\pi)^3\,R^4\,k T_s B\,L}.$$

**Clutter.** Unwanted echoes from ground, sea, rain or buildings can dwarf the
target. Crucially, clutter often scales with **range² (or less)**, while the
target scales with **range⁴** — so at long range a target may be *noise-limited*,
but at short range it is **clutter-limited**, and more transmit power doesn't
help (it lifts target and clutter together). The relevant ratio becomes the
**signal-to-clutter ratio (SCR)**, not SNR.

```mermaid
flowchart LR
    RX[Received echo] --> SUM[+]
    NOISE[Thermal noise kTsB] --> SUM
    CLUT[Clutter: ground / sea / rain] --> SUM
    SUM --> SP[Signal processor]
    SP -->|Doppler filtering| MTI[Reject zero-Doppler clutter]
    SP -->|matched filter| GAIN[Raise SNR]
    MTI --> DET[Detector]
    GAIN --> DET
    DET --> OUT[Declared targets]
```

The escape from clutter is **Doppler discrimination**: stationary clutter sits at
zero Doppler, so a moving target can be filtered out of it (MTI / pulse-Doppler,
Advanced course) even when raw clutter power is far larger.

**Next:** deciding *when* an echo counts as a detection.
