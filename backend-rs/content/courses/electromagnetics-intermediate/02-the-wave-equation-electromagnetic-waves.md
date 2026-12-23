# The wave equation & electromagnetic waves

Combine Maxwell's curl equations (take the curl of Faraday, substitute
Ampere-Maxwell) in empty space and out pops the **wave equation**:

$$\nabla^2 \vec{E} = \mu_0\varepsilon_0\,\frac{\partial^2 \vec{E}}{\partial t^2}.$$

This is the equation of any wave travelling at speed

$$c = \frac{1}{\sqrt{\mu_0\varepsilon_0}} \approx 3.00 \times 10^8\ \text{m/s}.$$

Maxwell computed this number from electrical measurements, found it matched the
measured speed of **light**, and concluded light *is* an electromagnetic wave.

## The plane wave

The simplest solution: $\vec{E}$ and $\vec{B}$ are perpendicular to each other
and to the direction of travel (a **transverse** wave), oscillating in step:

$$E(z,t) = E_0\cos(kz - \omega t), \qquad \frac{E_0}{B_0} = c, \qquad k = \frac{2\pi}{\lambda}, \quad \omega = 2\pi f.$$

Wavelength, frequency, and speed are locked together: $c = \lambda f$. Press Play
to watch the wave march to the right:

```plot
{"title": "A travelling plane wave E(z,t) = cos(kz - wt) - press Play", "xLabel": "position z", "yLabel": "E field", "xRange": [0, 12.566], "yRange": [-1.4, 1.4], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "time"}, "functions": [{"expr": "cos(x - t)", "label": "E(z, t)"}], "points": [{"xExpr": "t", "yExpr": "cos(t - t)", "label": "crest", "color": "#dc2626", "size": 6, "trail": true}]}
```

## In a medium

Inside a material the wave slows to $v = 1/\sqrt{\mu\varepsilon} = c/n$, where the
**refractive index** is $n = \sqrt{\varepsilon_r \mu_r}$. The frequency stays the
same but the wavelength shrinks. Slide $n$ to compress the wave:

```plot
{"title": "Wavelength shrinks in a medium of index n (slide n)", "xLabel": "position z", "yLabel": "E field", "xRange": [0, 12.566], "yRange": [-1.4, 1.4], "grid": true, "controls": [{"name": "n", "range": [1, 3], "value": 1.5, "label": "refractive index n"}], "functions": [{"expr": "cos(n*x)", "label": "shorter wavelength in medium"}]}
```

## Where this shows up

Every wireless link, every fiber-optic cable, every radar, every camera - all are
EM waves at different frequencies. The locked $c = \lambda f$ is why a 2.4 GHz
Wi-Fi wave is ~12.5 cm long (setting antenna sizes), and why GPS timing must
account for the finite speed of light.

```matlab
c = 3e8; f = 2.4e9;
lambda = c/f;             % Wi-Fi wavelength ~ 0.125 m
n = 1.5; v = c/n;         % speed in glass
```

```python
c, f = 3e8, 2.4e9
lam = c/f                 # wavelength ~ 0.125 m
n = 1.5; v = c/n          # speed in glass
```

**Next:** the orientation of the wave - polarization and the spectrum.
