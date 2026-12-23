# Toxic release and dispersion

Not every loss of containment burns; some releases are **toxic**, and the
harm depends on **how far the cloud travels** and **at what
concentration**. Consequence modelling has two stages: the **source term**
(how much, how fast, in what phase the material escapes) and the
**dispersion** (how the cloud spreads and dilutes downwind).

For a gas escaping through a hole, the **source term** is often a choked
(sonic) or subsonic orifice flow. Once airborne, the material dilutes.
Neutrally buoyant gases follow the classic **Gaussian plume model**;
denser-than-air gases (chlorine, propane) first slump and spread as a
**dense gas** before diluting - specialist tools like **PHAST, SLAB, or
ALOHA** handle this.

The centreline concentration of a continuous, ground-level Gaussian plume:

```text
Gaussian plume, continuous ground-level release, downwind centreline:

              Q
 C(x) = -----------------
         pi * u * sy * sz

 C  = concentration            Q  = release rate (mass/time)
 u  = wind speed               sy, sz = dispersion coefficients (grow
                                        with distance x; depend on
                                        Pasquill stability class A-F)
```

Atmospheric **stability class** matters enormously: a stable night (class
F, light wind) keeps a cloud tight and concentrated so it reaches far;
an unstable sunny day (class A) mixes it quickly. A worked estimate:

```python
import math

Q  = 0.05      # kg/s of toxic gas released
u  = 2.0       # m/s wind speed (light)
# dispersion coeffs at x = 500 m, stability class F (stable, worst case)
sy = 12.0      # m
sz = 6.5       # m

C = Q / (math.pi * u * sy * sz)   # kg/m3 on the centreline
print(round(C * 1e6, 1), "mg/m3") # -> 102.0 mg/m3 at 500 m
```

You then compare the predicted concentration and exposure duration against
**toxic endpoints**: **ERPG** (Emergency Response Planning Guidelines),
**AEGL** (Acute Exposure Guideline Levels), or **IDLH** (Immediately
Dangerous to Life or Health). If the distance to a harmful endpoint reaches
occupied areas, you must reduce the source (inherent safety), add
detection and isolation, or improve emergency response and land-use
planning around the site.

```mermaid
graph LR
    REL["Loss of containment"] --> SRC["Source term - rate and phase"]
    SRC --> DENSE{"Denser than air"}
    DENSE -->|"yes"| SLUMP["Dense gas slumps then dilutes"]
    DENSE -->|"no"| GAUSS["Gaussian plume dilutes downwind"]
    SLUMP --> CONC["Concentration versus distance"]
    GAUSS --> CONC
    CONC --> END["Compare to ERPG or AEGL or IDLH"]
```

Remember: model the source term, then disperse it with the right model for
the gas density and atmospheric stability, and compare the downwind
concentration to toxic endpoints to see whether people could be harmed and
how far the effect reaches.
