# Remote sensing & radar bands

Radar choices begin with **frequency band**, because wavelength governs antenna
size, resolution, atmospheric penetration and achievable bandwidth.

| Band | Frequency | Typical use |
| --- | --- | --- |
| HF/VHF | 3–300 MHz | Over-the-horizon, foliage/ground penetration |
| L | 1–2 GHz | Long-range surveillance, spaceborne SAR |
| S | 2–4 GHz | Air-traffic and weather radar |
| C | 4–8 GHz | Weather radar, SAR |
| X | 8–12 GHz | High-resolution imaging, marine, airborne |
| Ku/K/Ka | 12–40 GHz | Short-range, automotive, high resolution |
| W | 75–110 GHz | 77 GHz automotive, cloud radar |

The pattern: **lower bands** (long wavelength) penetrate weather, foliage and even
soil, but need large antennas and offer little bandwidth (coarse range
resolution). **Higher bands** (short wavelength) allow compact antennas, wide
bandwidth and fine resolution, but suffer more atmospheric and rain attenuation.

**Remote sensing** applications follow from this. **Weather radar** measures
rainfall from backscatter and (with dual polarisation) drop shape, and storm winds
from Doppler. **Spaceborne SAR** maps terrain, sea ice, deforestation and crops day
or night through cloud. **InSAR** measures ground subsidence and earthquake
deformation to the millimetre. **Scatterometers** infer ocean surface wind from sea
clutter; **altimeters** measure sea-surface height. **GPR** (ground-penetrating
radar) images buried utilities and archaeology. **Automotive radar** at 77 GHz
brings the whole toolkit — FMCW, Doppler, arrays — to every new car.

**Next:** put the pieces together in a system design.
