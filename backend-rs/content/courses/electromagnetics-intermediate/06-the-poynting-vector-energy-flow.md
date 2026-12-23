# The Poynting vector & energy flow

An EM wave carries **energy**, and the **Poynting vector** $\vec{S}$ says how
much and which way it flows - power per unit area (W/m^2):

$$\vec{S} = \frac{1}{\mu_0}\,\vec{E} \times \vec{B}.$$

It points in the direction the wave travels. For a plane wave, the
**time-averaged** magnitude (the intensity) is

$$\langle S \rangle = \frac{1}{2}\,c\,\varepsilon_0\,E_0^2 = \frac{E_0^2}{2\eta_0}, \qquad \eta_0 = \sqrt{\frac{\mu_0}{\varepsilon_0}} \approx 377\ \Omega.$$

The quantity $\eta_0$ is the **impedance of free space** - the ratio $E_0/B_0c$ -
which reappears constantly in antennas and shielding. Intensity grows with the
**square** of the field amplitude:

```plot
{"title": "Wave intensity grows as E0^2 (slide free-space impedance scale)", "xLabel": "field amplitude E0 (V/m)", "yLabel": "intensity S (W/m^2)", "xRange": [0, 20], "yRange": [0, 0.6], "grid": true, "controls": [{"name": "eta", "range": [200, 500], "value": 377, "label": "wave impedance (ohm)"}], "functions": [{"expr": "x^2/(2*eta)", "label": "S = E0^2 / (2 eta)"}]}
```

## Inverse-square spreading

A point source radiates equally in all directions, so its intensity drops as
$1/r^2$ - the power spreads over a sphere of area $4\pi r^2$:

$$S = \frac{P}{4\pi r^2}.$$

```plot
{"title": "Radiated intensity falls as 1/r^2 (slide source power)", "xLabel": "distance r (m)", "yLabel": "intensity (W/m^2)", "xRange": [0.5, 10], "yRange": [0, 4], "grid": true, "controls": [{"name": "P", "range": [10, 100], "value": 50, "label": "source power (W)"}], "functions": [{"expr": "P/(12.566*x^2)", "label": "S = P / (4 pi r^2)"}]}
```

## Radiation pressure

Because the wave carries momentum too, it pushes on whatever absorbs it -
**radiation pressure** $p = S/c$. Tiny, but real: the basis of **solar sails**
and a factor in comet tails pointing away from the Sun.

## Where this shows up

The Poynting vector is how engineers compute **antenna power density** (and
safety exposure limits), **solar panel** irradiance (~1 kW/m^2 at Earth),
**laser** intensity, and **microwave oven** heating. Even a DC circuit's energy,
strictly, flows through the *fields* around the wires, not inside the copper.

```matlab
eps0 = 8.854e-12; c = 3e8; E0 = 10;
S = 0.5*c*eps0*E0^2;      % time-averaged intensity (W/m^2)
p = S/c;                  % radiation pressure (Pa)
```

```python
eps0, c, E0 = 8.854e-12, 3e8, 10
S = 0.5*c*eps0*E0**2      # intensity (W/m^2)
p = S/c                   # radiation pressure (Pa)
```

**Next:** what happens when a wave hits a boundary.
