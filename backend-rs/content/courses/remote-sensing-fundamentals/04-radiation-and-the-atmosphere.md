# Radiation and the atmosphere

Radiation from the Sun must pass **through the atmosphere twice** - down to
the surface and back up to the sensor - and the atmosphere changes it along
the way. Two effects dominate: **scattering** and **absorption**.

**Scattering** redirects radiation off gas molecules and particles.
**Rayleigh scattering** (by molecules much smaller than the wavelength) is
strongly wavelength dependent:

```text
Rayleigh scattering intensity proportional to 1 / lambda^4
  short wavelengths (blue) scatter far more than long (red)
  ratio blue to red = (0.65 / 0.47)^4 = about 3.7x

This is why the clear sky looks blue and why haze adds a bluish
path radiance to imagery that correction must remove.
```

**Mie scattering** (by aerosols and dust of size near the wavelength)
affects longer wavelengths and is what haze and thin cloud do. **Absorption**
is different: water vapor, carbon dioxide and ozone absorb radiation at
specific wavelengths, blocking those bands entirely.

The wavelengths that pass through relatively unabsorbed are the
**atmospheric windows** - and sensors are deliberately designed to look
through them:

```text
Atmospheric windows (wavelengths that transmit well):
  0.4 - 2.5 micrometers   visible, near and shortwave infrared
  3 - 5 micrometers       mid-wave thermal
  8 - 14 micrometers      thermal infrared (land surface temperature)
  above ~1 mm             microwave (passes clouds, day or night)
```

The energy reaching the sensor is the surface signal **plus** an additive
**path radiance** from scattering (haze) and **minus** what absorption
removed. Separating the true surface signal from these atmospheric effects
is the job of atmospheric correction (a later lesson).

```mermaid
graph TD
    SUN["Solar radiation"] --> DOWN["Down through atmosphere"]
    DOWN --> SCAT["Scattering adds path radiance"]
    DOWN --> ABS["Absorption removes bands"]
    SCAT --> SURF["Surface reflects signal"]
    ABS --> SURF
    SURF --> UP["Up through atmosphere"]
    UP --> SENSOR["Sensor reads signal plus haze"]
```

Remember: design your bands to sit inside atmospheric windows, expect haze
to add a wavelength-dependent bias (worst in the blue), and expect
absorption bands to be unusable.
