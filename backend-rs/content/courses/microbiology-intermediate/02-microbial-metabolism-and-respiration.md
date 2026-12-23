
# Microbial metabolism and respiration

Microbes show unmatched metabolic versatility. Energy comes from light
(**phototrophs**) or chemicals (**chemotrophs**); electrons from organic
(**organotrophs**) or inorganic (**lithotrophs**) donors; carbon from CO2
(**autotrophs**) or organics (**heterotrophs**). Combinations define lifestyles
like the chemolithoautotroph.

```mermaid
flowchart LR
  GLU["Glucose"] -->|glycolysis| PYR["Pyruvate + ATP + NADH"]
  PYR -->|aerobic| TCA["TCA cycle + ETC + O2"]
  PYR -->|anaerobic| FERM["Fermentation (lactate / ethanol)"]
  TCA --> ATPH["High ATP yield"]
  FERM --> ATPL["Low ATP yield, regenerates NAD+"]
```

In **aerobic respiration** electrons flow down the chain to O2, the terminal
acceptor, building a proton-motive force for ATP synthase — high yield.
**Anaerobic respiration** uses alternative acceptors (nitrate, sulfate, Fe(III),
fumarate) with progressively lower energy. **Fermentation** uses no chain at
all: it regenerates NAD+ by reducing an organic intermediate, yielding only
substrate-level ATP.

ATP yield rises with the **redox potential gap** between donor and acceptor;
more positive acceptors release more energy, with diminishing returns:

```plot
{"title": "Energy yield vs terminal acceptor potential", "xLabel": "acceptor redox potential (relative)", "yLabel": "ATP yield (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "energy from electron drop", "color": "#16a34a"}]}
```

This ordering explains the **redox tower** and why microbes use the best
available acceptor first.

**Next:** how microbes control which genes they express.
