# Light fundamentals for engineers

Photonics is engineering with **light**. Light is an **electromagnetic wave**
*and* a stream of particles called **photons** - both pictures are true, and you
pick whichever makes the math easier.

## Wavelength, frequency and energy

A light wave has a **wavelength** $\lambda$ (the spacing of the wave, in metres)
and a **frequency** $f$ (cycles per second). In vacuum they multiply to the speed
of light:

$$c = \lambda f, \qquad c \approx 3 \times 10^8\ \text{m/s}.$$

Each photon carries a tiny packet of energy set by the frequency (the Planck
relation):

$$E = h f = \frac{h c}{\lambda}, \qquad h \approx 6.626 \times 10^{-34}\ \text{J s}.$$

Shorter wavelength = higher frequency = **more energetic** photons. Engineers
usually quote photon energy in **electron-volts (eV)**, with the handy rule
$E(\text{eV}) \approx 1240 / \lambda(\text{nm})$. Slide the wavelength and watch
the photon energy climb as you move toward the blue:

```plot
{"title": "Photon energy vs wavelength: E(eV) = 1240 / lambda(nm)", "xLabel": "wavelength lambda (nm)", "yLabel": "photon energy (eV)", "xRange": [200, 1600], "yRange": [0, 6.5], "grid": true, "controls": [{"name": "lam", "range": [200, 1600], "value": 550, "label": "wavelength (nm)"}], "functions": [{"expr": "1240/x", "label": "E = 1240/lambda"}], "points": [{"xExpr": "lam", "yExpr": "1240/lam", "label": "selected", "color": "#dc2626", "size": 7}]}
```

## The electromagnetic spectrum

Visible light is a sliver (about 380 to 750 nm) of a vast spectrum. Photonics
engineers care most about the **near-infrared**, where optical fibers and silicon
detectors work best.

| Band | Wavelength | Where it matters |
|------|-----------|------------------|
| Ultraviolet | 10-380 nm | sterilization, lithography |
| Visible | 380-750 nm | displays, lighting, cameras |
| Near-infrared | 750-1600 nm | fiber comms, LiDAR, remotes |
| Mid/far IR | 1.6-1000 um | thermal imaging, gas sensing |

## Refractive index

In a material, light slows to $v = c / n$, where $n$ is the **refractive index**
(about 1.0 for air, 1.5 for glass, 3.5 for silicon). A higher $n$ means slower
light and a shorter wavelength inside the material - the seed of every lens,
fiber and waveguide.

```matlab
h = 6.626e-34; c = 3e8;
lam = 1550e-9;                 % a fiber-comms wavelength
f = c/lam;                     % ~193 THz
E_J = h*f;  E_eV = E_J/1.602e-19;  % photon energy
```

```python
h, c = 6.626e-34, 3e8
lam = 1550e-9                  # a fiber-comms wavelength
f = c/lam                      # ~193 THz
E_J = h*f
E_eV = E_J/1.602e-19           # photon energy in eV
```

> **Real-world hook:** your TV remote, a LiDAR on a self-driving car, and a
> transatlantic fiber all use near-infrared light you cannot see - chosen because
> silicon detectors and glass fibers love those wavelengths.

**Next:** how light bends and gets trapped - the basis of fibers.
