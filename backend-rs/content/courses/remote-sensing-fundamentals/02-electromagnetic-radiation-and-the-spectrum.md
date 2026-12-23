# Electromagnetic radiation and the spectrum

All remote sensing begins with **electromagnetic (EM) radiation** - energy
that travels as coupled electric and magnetic waves at the speed of light,
needing no medium. A wave is described by its **wavelength** (lambda, the
distance between crests) and its **frequency** (nu, cycles per second). The
two are tied together by the speed of light:

```text
c = lambda * nu
  c      = speed of light = 3.0 x 10^8 m/s
  lambda = wavelength (m)
  nu     = frequency (Hz)

Photon energy:  E = h * nu = h * c / lambda
  h = Planck constant = 6.626 x 10^-34 J s

Example: green light, lambda = 0.55 micrometers
  nu = c / lambda = 3.0e8 / 0.55e-6 = 5.45 x 10^14 Hz
```

Two consequences matter. Shorter wavelength means **higher frequency and
higher energy** per photon (energy is inversely proportional to lambda).
And the full **electromagnetic spectrum** is just one continuum ordered by
wavelength - remote sensing uses named regions of it:

- **Visible** - about 0.4 to 0.7 micrometers (blue, green, red).
- **Near infrared (NIR)** - about 0.7 to 1.3 micrometers.
- **Shortwave infrared (SWIR)** - about 1.3 to 3 micrometers.
- **Thermal infrared (TIR)** - about 3 to 14 micrometers (emitted heat).
- **Microwave** - about 1 mm to 1 m (radar, all-weather).

The Sun is the dominant source in the visible and near infrared; the Earth
itself emits in the thermal infrared. Wavelength is measured in
**micrometers** (1 micrometer = 10^-6 m) for optical and infrared, and in
centimeters for microwave.

```mermaid
graph LR
    GAMMA["Gamma and X ray"] --> UV["Ultraviolet"]
    UV --> VIS["Visible 0.4 to 0.7 um"]
    VIS --> NIR["Near infrared"]
    NIR --> SWIR["Shortwave infrared"]
    SWIR --> TIR["Thermal infrared"]
    TIR --> MW["Microwave and radar"]
```

Remember: one continuum, ordered by wavelength; shorter wavelength carries
more energy; each sensor is built to read specific regions of it.
