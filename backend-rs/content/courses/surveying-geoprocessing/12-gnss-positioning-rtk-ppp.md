# GNSS positioning (RTK, PPP)

**GNSS (Global Navigation Satellite System)** is the family of satellite
constellations - **GPS** (USA), **GLONASS**, **Galileo**, **BeiDou** -
that a receiver uses to fix its position. The receiver measures the
distance to several satellites and **trilaterates** its location; you need
at least **four** satellites to solve for the three coordinates plus the
receiver clock error.

A phone's GNSS is accurate to a few metres - fine for navigation, useless
for surveying. Survey accuracy comes from **differential** techniques that
cancel the shared errors (atmosphere, orbits) between receivers:

- **RTK (Real-Time Kinematic)** - a **base** receiver on a known point
  streams corrections (by radio or internet/NTRIP) to a moving **rover**,
  which computes **centimetre**-level positions **in real time**. Ideal
  for staking out and detailed survey. Range is limited by the baseline to
  the base (or you use a network of reference stations, like the Brazilian
  **RBMC**).
- **PPP (Precise Point Positioning)** - a **single** receiver logs data
  and uses precise satellite orbit and clock products (from IGS/IBGE) to
  reach centimetre-to-decimetre accuracy **without a local base**. It
  needs a longer occupation to converge but works anywhere.

Remember the height caveat from lesson 1 - GNSS gives ellipsoidal height,
so apply the geoid model:

```text
Positioning mode vs typical accuracy:
  Standalone (single receiver, code):   ~2 to 5 m
  RTK (base + rover, real time):        ~1 to 3 cm  (horizontal)
  PPP (single receiver, post-process):  ~a few cm to dm

Orthometric height still needs the geoid model:
  H = h - N     (e.g. MAPGEO2015 in Brazil)
```

```mermaid
graph TD
    SATS["GNSS satellites four or more"] --> ROVER["Rover receiver"]
    BASE["Base on known point"] --> CORR["Corrections by radio or NTRIP"]
    CORR --> ROVER
    ROVER --> RTK["RTK centimetre in real time"]
    SATS --> PPP["Single receiver logs data"]
    PPP --> PROD["Precise orbit and clock products"]
    PROD --> POST["PPP centimetre post processed"]
```

Remember: **RTK** buys you real-time centimetres with a base and radio
link; **PPP** buys you centimetres from one receiver but needs
post-processing and time to converge. Both beat a standalone fix by orders
of magnitude.
