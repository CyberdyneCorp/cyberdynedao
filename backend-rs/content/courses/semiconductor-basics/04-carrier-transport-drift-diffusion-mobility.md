# Carrier transport: drift, diffusion & mobility

Carriers move by **two mechanisms**, and every device current is one or both.

## Drift: pushed by a field

Apply an electric field $E$ and carriers accelerate, then scatter off lattice
vibrations and impurities, reaching an average **drift velocity** proportional to
the field:

$$v_d = \mu E,$$

where $\mu$ is the **mobility** (cm^2/V.s). Electrons are nimbler than holes
($\mu_n \approx 1350$, $\mu_p \approx 480$ in silicon). The drift current density
adds both carriers:

$$J_{drift} = q\,(n\,\mu_n + p\,\mu_p)\,E = \sigma E,$$

which is just **Ohm's law** with **conductivity** $\sigma = q(n\mu_n + p\mu_p)$.
Conductivity scales straight with doping -- slide it:

```plot
{"title": "Conductivity vs doping (n-type, log10 Nd)", "xLabel": "log10 doping Nd (cm^-3)", "yLabel": "conductivity sigma (S/cm)", "xRange": [14, 19], "yRange": [0, 250], "grid": true, "controls": [{"name": "mu", "range": [200, 1400], "value": 1350, "label": "electron mobility mu (cm^2/Vs)"}], "functions": [{"expr": "0.00000000000000000016*mu*pow(10,x)", "label": "sigma = q*mu*Nd"}]}
```

(That leading constant is the electron charge $q = 1.6\times 10^{-19}$ C written
as a decimal so the plot compiler accepts it.)

## Diffusion: spreading down a gradient

Where carrier density is uneven, random thermal motion makes carriers spread from
crowded to sparse regions -- **diffusion** -- exactly like a drop of ink in water:

$$J_{n,diff} = q\,D_n\,\frac{dn}{dx}, \qquad J_{p,diff} = -q\,D_p\,\frac{dp}{dx}.$$

The **diffusion coefficient** $D$ and mobility are not independent; thermal
physics ties them by the **Einstein relation**:

$$\frac{D}{\mu} = \frac{kT}{q} = V_T \approx 0.0259\ \text{V at 300 K}.$$

A concentration that decays exponentially into the bulk (the minority-carrier
profile in a diode) sets up a constant diffusion current:

```plot
{"title": "Minority-carrier diffusion profile into the bulk", "xLabel": "distance x (diffusion lengths)", "yLabel": "excess carrier density (normalized)", "xRange": [0, 5], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-x)", "label": "excess n(x) ~ exp(-x/L)"}]}
```

## Velocity saturation (a preview)

$v_d = \mu E$ only holds at low fields. Push the field hard and the velocity
**saturates** near $10^7$ cm/s (carriers dump energy to the lattice as fast as
they gain it). That ceiling caps how fast a short transistor can switch -- a
recurring theme in the Advanced course.

## Real-world hook

A **Hall-effect sensor** measures a magnetic field by deflecting drifting
carriers; a **strain gauge** and a **thermistor** exploit how $\mu$ and carrier
density change with stress and temperature. The mobility/temperature dependence
is also why chips slow down as they heat up.

```matlab
q = 1.602e-19; mun = 1350; Nd = 1e17;
sigma = q*mun*Nd;          % conductivity (S/cm)
Dn = 0.02585*mun;          % Einstein relation -> diffusion coeff
```

```python
q, mun, Nd = 1.602e-19, 1350, 1e17
sigma = q*mun*Nd           # conductivity (S/cm)
Dn = 0.02585*mun           # Einstein relation -> diffusion coeff
```

**Next:** carriers appearing and vanishing -- generation & recombination.
