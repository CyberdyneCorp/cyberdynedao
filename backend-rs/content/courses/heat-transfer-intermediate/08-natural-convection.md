
# Natural convection

Without a fan or pump, density differences from heating drive **buoyant** flow.
The governing group is the **Rayleigh number**

$$Ra_L = \frac{g\,\beta\,(T_s - T_\infty)\,L^3}{\nu\,\alpha},$$

where $\beta$ is the thermal expansion coefficient ($\beta = 1/T$ for an ideal
gas). Correlations take the form $\overline{Nu}_L = C\,Ra_L^{\,n}$ with $n=1/4$
in laminar and $n=1/3$ in turbulent regimes. For a vertical plate, Churchill-Chu
gives a single smooth expression spanning both.

Natural convection coefficients are small (a few W/m²·K in air), so natural-only
cooling limits power density — the reason CPUs need fans and why passive heat
sinks are large and finned. The cube-law on $L$ means small objects barely
convect naturally and lose proportionally more by radiation.

```plot
{"title": "Natural-convection Nu vs Rayleigh number (laminar exponent 1/4)", "xLabel": "Ra (10^6 units)", "yLabel": "Nu", "xRange": [0.1, 10], "yRange": [0, 60], "grid": true, "functions": [{"expr": "0.59*(1000000*x)^0.25", "label": "Nu = 0.59 Ra^(1/4)", "color": "#16a34a"}]}
```

```matlab
g = 9.81; beta = 1/300; nu = 1.6e-5; alpha = 2.2e-5; % air ~300 K
Ts = 350; Tinf = 300; L = 0.3;       % vertical plate, m
Ra = g*beta*(Ts-Tinf)*L^3/(nu*alpha);
Nu = 0.59*Ra^0.25;                   % laminar vertical plate
k = 0.026; h = Nu*k/L;
fprintf('Ra=%.2e  Nu=%.1f  h=%.2f W/m^2K\n', Ra, Nu, h);
```

**Next:** transient conduction and the lumped-capacitance model.
