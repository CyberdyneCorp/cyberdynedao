
# Bioelectricity: Nernst and membrane potentials

A resting cell holds a voltage across its membrane, typically about $-70$ mV
inside. It arises because ion gradients (set by pumps) act through selectively
permeable channels. For a single permeant ion, the equilibrium voltage is the
**Nernst potential**
$$E_{ion} = \frac{RT}{zF}\ln\frac{[\text{ion}]_{out}}{[\text{ion}]_{in}}.$$

For K$^+$ this is near $-90$ mV; for Na$^+$, near $+60$ mV. With several ions
permeant, the **Goldman-Hodgkin-Katz** equation weights each by its permeability,
giving the actual resting potential dominated by whichever ion the membrane lets
through most.

The membrane behaves electrically as a capacitor in parallel with conductances,
with time constant $\tau = R_m C_m$ — typically a few milliseconds.

```plot
{"title": "Nernst potential vs concentration ratio", "xLabel": "[out]/[in]", "yLabel": "E (mV, monovalent)", "xRange": [0.1, 20], "yRange": [-80, 80], "grid": true, "functions": [{"expr": "26.7*log(x)", "label": "(RT/F) ln(ratio)", "color": "#dc2626"}]}
```

The logarithmic law means large gradients give only modest voltages — yet enough
to fire a neuron.

**Next:** the action potential and Hodgkin-Huxley.
