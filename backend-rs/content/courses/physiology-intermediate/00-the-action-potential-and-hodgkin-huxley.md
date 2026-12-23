
# The action potential and Hodgkin–Huxley

An **action potential (AP)** is an all-or-none spike that propagates along
excitable membranes. Subthreshold depolarisation opens **voltage-gated Na⁺
channels**; if threshold (~ −55 mV) is reached, Na⁺ influx drives a regenerative
upstroke (positive feedback) toward $E_{Na}$. Na⁺ channels then **inactivate**
and slower **voltage-gated K⁺ channels** open, repolarising and briefly
hyperpolarising the cell. The **refractory period** enforces one-way, discrete
firing.

**Hodgkin and Huxley (1952)** quantified this in the squid axon with a circuit
model. Membrane current is

$$I_m=C_m\frac{dV}{dt}+g_{Na}m^3h(V-E_{Na})+g_K n^4(V-E_K)+g_L(V-E_L)$$

where $m$, $h$ and $n$ are voltage- and time-dependent **gating variables** each
obeying first-order kinetics. The model reproduces threshold, shape and
conduction velocity, and earned the 1963 Nobel Prize.

```mermaid
flowchart LR
  D[Depolarisation to threshold] --> Na[Na+ channels open: upstroke]
  Na --> I[Na+ inactivation]
  I --> K[K+ channels open: repolarisation]
  K --> H[Hyperpolarisation] --> Rest[Resting potential]
```

```plot
{"title": "Na+ channel activation gate (sigmoid) vs voltage", "xLabel": "membrane potential (shifted, mV)", "yLabel": "open probability m_inf", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "m_inf(V)", "color": "#dc2626"}]}
```

**Next:** synapses, muscle and excitation–contraction coupling.
