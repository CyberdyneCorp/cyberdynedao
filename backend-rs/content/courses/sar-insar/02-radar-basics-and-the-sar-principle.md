# Radar basics and the SAR principle

**Radar** (Radio Detection and Ranging) transmits a microwave pulse and
listens for the echo. The time delay gives **range** (distance) and the
returned power tells you about the surface. Because the sensor supplies
its own energy, it is an **active** system - independent of the Sun.

SAR sensors use microwave **bands**, named by wavelength. Longer waves
penetrate vegetation more; shorter waves resolve finer detail:

```text
Band   Wavelength    Example missions
X       ~3.1 cm      TerraSAR-X, COSMO-SkyMed
C       ~5.6 cm      Sentinel-1, RADARSAT-2
L       ~23.5 cm     ALOS-2 PALSAR, NISAR (L)

Frequency and wavelength:  f = c / lambda
For C-band:  f = 3.0e8 / 0.056  =  5.36 GHz
```

The hard problem is **azimuth resolution** (along the flight track). A
real antenna's resolution is set by its beamwidth, which is proportional
to `wavelength / antenna_length`. To get metre-scale resolution from
orbit with a real aperture you would need an antenna kilometres long -
impossible.

The **synthetic aperture** trick: the radar keeps pulsing as the
satellite flies, so any point on the ground is illuminated over a long
stretch of the orbit. By coherently combining all those echoes (using the
Doppler history of the target), the processor **synthesizes** an aperture
as long as that illuminated stretch. The remarkable result:

```text
Azimuth resolution (SAR)  ~=  L / 2
where L is the real antenna length along-track.

A 10 m antenna therefore yields ~5 m azimuth resolution,
INDEPENDENT of range - the further target is illuminated longer,
which exactly compensates. This is the SAR principle.
```

```mermaid
graph LR
    TX["Transmit pulse"] --> ECHO["Receive echoes along orbit"]
    ECHO --> DOP["Doppler history per target"]
    DOP --> SYN["Synthesize long aperture"]
    SYN --> FOCUS["Focus into sharp image"]
    FOCUS --> RES["Fine azimuth resolution"]
```

Remember: SAR trades a physically huge antenna for computation - it flies
a small antenna and builds a virtual one from the motion.
