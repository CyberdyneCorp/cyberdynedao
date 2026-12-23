
# Le Chatelier & the van 't Hoff equation

**Le Chatelier's principle** gives the qualitative response: a system at
equilibrium that is disturbed (concentration, pressure, temperature) shifts to
partly oppose the disturbance. Adding reactant pushes the reaction forward;
compressing a gas mixture favours the side with fewer moles of gas.

The quantitative version for temperature is the **van 't Hoff equation**,
obtained by differentiating $\ln K = -\Delta_r G^\circ/RT$:

$$\frac{d \ln K}{dT} = \frac{\Delta_r H^\circ}{R T^2}, \qquad
\ln K = -\frac{\Delta_r H^\circ}{R}\frac{1}{T} + \frac{\Delta_r S^\circ}{R}.$$

So a plot of $\ln K$ against $1/T$ is a straight line of slope
$-\Delta_r H^\circ/R$. For an **exothermic** reaction ($\Delta_r H^\circ < 0$),
$K$ *decreases* as temperature rises — heating disfavours products:

```plot
{"title": "ln K vs 1/T (van 't Hoff, exothermic: positive slope)", "xLabel": "1/T (relative)", "yLabel": "ln K", "xRange": [0, 5], "yRange": [-2, 8], "grid": true, "functions": [{"expr": "2*x - 1", "label": "slope = −ΔrH°/R > 0", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  D["Disturbance (add heat / reactant / pressure)"] --> S["System shifts to oppose it"]
  S --> NEW["New equilibrium position"]
```

**Next:** how *fast* a reaction reaches equilibrium — rate laws.
