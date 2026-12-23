
# Electrochemistry & the Nernst equation

Redox reactions transfer electrons, and an electrochemical cell turns that
transfer into measurable voltage. The maximum electrical work links cell
potential to Gibbs energy:

$$\Delta_r G = -n F E, \qquad \Delta_r G^\circ = -n F E^\circ,$$

where $n$ is the number of electrons, $F$ the Faraday constant and $E^\circ$ the
standard cell potential (from a table of half-cell reduction potentials). A
spontaneous (galvanic) cell has $E > 0$.

Away from standard conditions, the **Nernst equation** gives the potential as a
function of composition:

$$E = E^\circ - \frac{RT}{nF}\ln Q.$$

As the reaction proceeds, $Q$ rises toward $K$ and the potential falls toward
zero (a dead battery). For $n=1$ at room temperature, $E$ drops by about
59 mV per decade of $Q$ — its logarithmic decline:

```plot
{"title": "Cell potential vs reaction quotient (Nernst, E°=1, RT/nF=0.5)", "xLabel": "Q", "yLabel": "E (V)", "xRange": [0.1, 5], "yRange": [-0.5, 2], "grid": true, "functions": [{"expr": "1 - 0.5*log(x)", "label": "E = E° − (RT/nF) ln Q", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  AN["Anode (oxidation, loses e−)"] -->|"electrons via wire"| CAT["Cathode (reduction, gains e−)"]
  SALT["Salt bridge"] -.->|"ion balance"| AN
  SALT -.-> CAT
```

**Next:** check your mastery — the Intermediate quiz.
