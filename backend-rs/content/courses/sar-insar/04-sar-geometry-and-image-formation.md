# SAR geometry and image formation

A SAR looks **sideways**, not straight down - it is a **side-looking**
sensor. Two axes define the image:

- **Range** (across-track) - measured by echo time delay. The radar
  cannot separate two points at the same distance, hence the side-look.
- **Azimuth** (along-track) - the flight direction, resolved by the
  synthetic aperture.

The **look angle** and **incidence angle** describe the viewing geometry.
Range measured along the radar beam is **slant range**; projected onto the
flat Earth it becomes **ground range**:

```text
ground_range = slant_range / sin(incidence_angle)

Slant-to-ground pixel spacing also depends on incidence:
d_ground = d_slant / sin(theta_i)
```

Because the radar orders pixels by distance, terrain relief distorts the
image in ways unique to SAR:

- **Foreshortening** - slopes facing the radar look compressed.
- **Layover** - a tall feature's top is nearer the radar than its base,
  so it is imaged *before* (laid over) the base.
- **Shadow** - ground behind a steep feature receives no pulse and returns
  nothing (black).

The raw echoes are **focused** into a **Single Look Complex (SLC)** image:
each pixel is a complex number with **amplitude** (return strength) and
**phase** (sub-wavelength range info). That phase is what makes InSAR
possible later.

```mermaid
graph TD
    ORBIT["Side looking sensor"] --> RANGE["Range from echo delay"]
    ORBIT --> AZI["Azimuth from synthetic aperture"]
    RANGE --> SLANT["Slant range image"]
    SLANT --> DIST["Foreshortening layover shadow"]
    SLANT --> SLC["Focused SLC complex pixels"]
    SLC --> AMP["Amplitude and phase"]
```

Remember: SAR images live in radar coordinates (slant range and azimuth),
carry complex amplitude and phase, and distort terrain by distance - not
the perspective distortions of an optical camera.
