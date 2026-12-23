
# Accumulators and transient analysis

An **accumulator** stores energy in a compressed-gas precharge behind a
bladder/piston. It supplies peak flow, absorbs shocks, dampens pulsation and
holds pressure during pump-off. Gas-side behaviour follows a polytropic law:

$$p_1 V_1^n = p_2 V_2^n,$$

with $n\approx 1$ (isothermal, slow) to $1.4$ (adiabatic, fast). Sizing for a
duty cycle uses the swept gas volume between $p_1$ (precharge ~90 % of min
working) and $p_2$ (max working).

**Transients** matter because oil is nearly incompressible. Sudden valve closure
sends a **pressure wave** — the **Joukowsky** surge:

$$\Delta p = \rho\,a\,\Delta v,$$

where $a=\sqrt{\beta/\rho}$ is the wave speed (~1200-1400 m/s in oil). The wave
returns in $2L/a$; closing faster than this gives the full surge — a major cause
of burst lines and noise, mitigated by accumulators, slow-shift valves and
softer hoses.

```plot
{"title": "Joukowsky surge vs velocity change", "xLabel": "velocity change dv (m/s)", "yLabel": "pressure surge (bar)", "xRange": [0, 5], "yRange": [0, 80], "grid": true, "functions": [{"expr": "0.87*1300*x/100", "label": "dp = rho a dv", "color": "#dc2626"}]}
```

```python
rho, beta = 870.0, 1.4e9
a = (beta/rho)**0.5            # wave speed, m/s
dv = 3.0                       # m/s flow stopped
dp = rho*a*dv                  # Pa surge
L = 5.0
print(f"a={a:.0f} m/s, surge={dp/1e5:.0f} bar, return time={2*L/a*1000:.1f} ms")
```

**Next:** simulate and optimise the whole system.
