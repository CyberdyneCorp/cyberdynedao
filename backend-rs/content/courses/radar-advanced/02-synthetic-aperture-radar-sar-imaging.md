# Synthetic aperture radar (SAR) & imaging

A real antenna's cross-range resolution degrades with range ($R\,\theta \approx
R\lambda/D$) — useless for fine imaging from orbit. **Synthetic aperture radar**
beats this by moving the radar along a track and **coherently combining** echoes
collected over a long flight path, synthesising an aperture far larger than the
physical antenna.

```mermaid
flowchart TB
    PLAT[Moving platform: aircraft / satellite] --> PATH[Flies along-track]
    PATH --> P1[Pulse 1 echo]
    PATH --> P2[Pulse 2 echo]
    PATH --> P3[Pulse N echo]
    P1 --> COMB[Coherent combination = synthetic aperture]
    P2 --> COMB
    P3 --> COMB
    COMB --> AZ[Azimuth focusing]
    GEO[Range = slant timing] --> IMG[2-D SAR image]
    AZ --> IMG
```

The striking result: SAR **azimuth resolution** depends only on the real antenna
length $L$, and is *independent of range*:

$$\Delta x_{\text{az}} \approx \frac{L}{2}.$$

A **shorter** real antenna gives **finer** resolution (it has a wider beam, so any
ground patch is seen over a longer synthetic aperture). Range resolution still
comes from bandwidth, so SAR pairs a wideband chirp (range) with along-track
coherent integration (azimuth) to form a true 2-D image.

The processing is demanding — precise platform motion, phase coherence over the
aperture, and azimuth compression matched to the changing target range (a chirp in
slow time). Variants extend it: **spotlight** SAR steers the beam to dwell on a
patch for higher resolution; **interferometric** SAR (InSAR) uses two passes to
extract terrain height and millimetre ground deformation; **GMTI** detects moving
targets that smear in ordinary SAR.

**Next:** steering the beam with no moving parts.
