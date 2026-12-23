# GNSS constellations and signals

**GNSS** is an umbrella term for the four global satellite navigation
systems, each a **constellation** of satellites in medium Earth orbit
(around 20000 km altitude):

- **GPS** - United States, about 31 satellites, six orbital planes.
- **GLONASS** - Russia, about 24 satellites.
- **Galileo** - European Union, about 24 to 30 satellites.
- **BeiDou** - China, about 30 satellites in mixed orbits.

A modern receiver is **multi-constellation**: tracking GPS plus Galileo
plus others at once means more satellites in view, better geometry, and a
fix even in tight urban canyons.

Each satellite continuously broadcasts a low-power **radio signal** on
L-band frequencies (for example GPS **L1 at 1575.42 MHz** and **L5 at
1176.45 MHz**). The signal carries three things layered together:

- A **carrier** - the raw sine wave at the L-band frequency.
- A **ranging code** - a known pseudo-random noise (PRN) sequence unique
  to each satellite, that the receiver correlates against to measure
  travel time and to tell satellites apart.
- The **navigation message** - the satellite's own clock correction and
  **ephemeris** (precise orbit), so the receiver knows exactly where the
  satellite was when it transmitted.

Because the code and carrier travel at the speed of light, timing is
everything. The carrier wavelength is tiny - which is what later makes
centimetre positioning possible:

```text
lambda = c / f
c = 299792458 m/s        (speed of light)
f_L1 = 1575.42e6 Hz      (GPS L1 frequency)

lambda_L1 = 299792458 / 1575.42e6
          = 0.1903 m      (about 19 cm per carrier cycle)
```

```mermaid
graph TD
    SAT["GNSS satellite"] --> CAR["Carrier L band sine wave"]
    SAT --> CODE["PRN ranging code"]
    SAT --> NAV["Navigation message"]
    NAV --> EPH["Ephemeris satellite orbit"]
    NAV --> CLK["Satellite clock correction"]
    CODE --> RX["Receiver correlates and measures time"]
    CAR --> RX
```

Remember: several independent constellations, each satellite broadcasting
a coded signal plus its own position and clock - that is the raw material
a receiver turns into a fix.
