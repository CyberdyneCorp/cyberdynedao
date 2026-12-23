
# Bioenergetics: ATP and redox

Whether a reaction proceeds depends on the **Gibbs free-energy change**: $\Delta
G = \Delta H - T\Delta S$. A reaction is spontaneous (**exergonic**) when
$\Delta G < 0$ and requires input (**endergonic**) when $\Delta G > 0$. Cells run
unfavourable reactions by **coupling** them to favourable ones.

The universal coupling agent is **ATP**. Hydrolysing its terminal phosphoanhydride
bond releases $\Delta G'^{\circ} \approx -30.5\,\mathrm{kJ/mol}$; in the cell,
where the ATP/ADP ratio is far from equilibrium, the actual release is closer to
$-50\,\mathrm{kJ/mol}$. ATP is not long-term storage but a high-turnover currency
— a human regenerates roughly their body mass in ATP each day.

```mermaid
flowchart LR
  CAT["Catabolism (exergonic)"] -->|"ΔG < 0"| ADP["ADP + Pi → ATP"]
  ATP["ATP"] -->|"hydrolysis ΔG < 0"| WORK["Drives endergonic work"]
  WORK --> ADP
```

The other currency is **redox**: electron carriers **NAD⁺/NADH** and **FAD/FADH₂**
shuttle reducing power. A carrier's tendency to accept electrons is its standard
**reduction potential** $E^{\circ\prime}$, and the energy available from
transferring electrons is $\Delta G^{\circ\prime} = -nF\,\Delta E^{\circ\prime}$.
Electrons flow spontaneously from low to high potential, releasing energy that
the cell captures.

```plot
{"title": "Free energy stored vs ATP equivalents made", "xLabel": "ATP synthesised (mol)", "yLabel": "energy captured (kJ)", "xRange": [0, 10], "yRange": [0, 320], "grid": true, "functions": [{"expr": "30.5*x", "label": "≈ 30.5 kJ per ATP", "color": "#16a34a"}]}
```

**Next:** the pathway that begins glucose catabolism — glycolysis.
