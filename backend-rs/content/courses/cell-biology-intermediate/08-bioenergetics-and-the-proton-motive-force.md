
# Bioenergetics and the proton-motive force

Reactions proceed when the **Gibbs free-energy change** is negative:
$\Delta G = \Delta G^{\circ\prime} + RT\ln Q$, where $Q$ is the
mass-action ratio. ATP hydrolysis ($\Delta G^{\circ\prime} \approx -30.5$ kJ/mol)
is exergonic and is **coupled** to drive unfavourable reactions.

Oxidative phosphorylation stores energy in an electrochemical proton gradient,
the **proton-motive force**:

$$\Delta p = \Delta\psi - \frac{2.3RT}{F}\,\Delta\text{pH},$$

combining the membrane potential $\Delta\psi$ and the pH difference. ATP synthase
uses $\Delta p$ to phosphorylate ADP; roughly 4 H⁺ pass per ATP.

```mermaid
flowchart LR
  NADH["NADH/FADH2"] --> ETC["Complexes I-IV pump H+"]
  ETC --> PMF["Proton-motive force (delta-p)"]
  PMF --> SYN["ATP synthase (Complex V)"]
  SYN --> ATP["ATP"]
```

The **redox potential** of carriers sets the energy released as electrons fall
from NADH ($E^{\circ\prime} \approx -0.32$ V) to O2 (+0.82 V). The accumulated
free energy as electrons traverse the chain grows steeply then levels —
think of cumulative energy released along the electron path:

```plot
{"title": "Cumulative free energy along the electron transport chain", "xLabel": "electron progress through complexes", "yLabel": "cumulative -deltaG (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "cumulative energy", "color": "#16a34a"}]}
```

**Next:** how proteins reach the right compartment.
