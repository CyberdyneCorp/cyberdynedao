
# The action potential and Hodgkin-Huxley

A neuron fires by briefly, dramatically changing its ion permeabilities. The
**Hodgkin-Huxley** model (Nobel 1963) describes the squid axon with
voltage-gated Na$^+$ and K$^+$ conductances whose gating variables ($m$, $h$,
$n$) follow first-order kinetics. The membrane equation is
$$C_m \frac{dV}{dt} = -g_{Na}m^3h(V-E_{Na}) - g_K n^4(V-E_K) - g_L(V-E_L) + I.$$

A suprathreshold stimulus triggers regenerative Na$^+$ influx (depolarisation),
then delayed K$^+$ efflux and Na$^+$ inactivation (repolarisation), producing the
all-or-none spike. The model is **excitable**: below threshold nothing happens;
above it, a full ~100 mV spike fires regardless of stimulus size.

```mermaid
flowchart LR
  A[Stimulus depolarizes V] --> B{V > threshold?}
  B -->|no| C[Decay back to rest]
  B -->|yes| D[Na+ channels open: upstroke]
  D --> E[K+ open, Na+ inactivate: downstroke]
  E --> F[Refractory period]
  F --> A
```

```plot
{"title": "Channel open-probability vs voltage (sigmoid gating)", "xLabel": "depolarization (mV above rest)", "yLabel": "open probability", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "voltage-gated activation", "color": "#2563eb"}]}
```

The sigmoid gating curve is what makes neurons threshold devices.

**Next:** test your grasp of the quantitative core.
