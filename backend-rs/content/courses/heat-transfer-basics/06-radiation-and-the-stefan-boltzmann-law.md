
# Radiation and the Stefan-Boltzmann law

Every surface above absolute zero emits thermal radiation. A perfect emitter (a
**blackbody**) radiates at the maximum possible rate given by the
**Stefan-Boltzmann law**:

$$E_b = \sigma\,T^4, \qquad \sigma = 5.67\times10^{-8}\ \text{W/m}^2\text{K}^4,$$

with $T$ in **kelvin**. Real surfaces emit a fraction $\varepsilon$ (the
**emissivity**, $0 \le \varepsilon \le 1$) of this. The *net* exchange between a
small surface at $T_s$ and large surroundings at $T_{sur}$ is

$$q = \varepsilon\,\sigma\,A\,(T_s^4 - T_{sur}^4).$$

The fourth-power dependence makes radiation dominate at high temperature: a
furnace wall at 1000 K radiates far more than at 500 K. Note temperatures must be
absolute — a common student error is using °C in $T^4$.

```plot
{"title": "Blackbody emissive power vs temperature", "xLabel": "temperature T (100 K units)", "yLabel": "E_b (relative)", "xRange": [3, 10], "yRange": [0, 110], "grid": true, "functions": [{"expr": "0.01*x^4", "label": "E_b ~ T^4", "color": "#dc2626"}]}
```

Polished metals have low emissivity ($\varepsilon \approx 0.05$) and stay cool by
radiating little; oxidized or painted surfaces have $\varepsilon \approx 0.9$.
This is why spacecraft and vacuum flasks use shiny multilayer foils.

```python
sigma = 5.67e-8
eps, A = 0.9, 0.5
Ts, Tsur = 400.0, 300.0          # kelvin
q = eps * sigma * A * (Ts**4 - Tsur**4)
print(f"Net radiative heat rate = {q:.1f} W")  # -> ~446 W
```

**Next:** combining the modes with the energy balance.
