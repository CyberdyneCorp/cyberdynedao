
# Statistical physics of macromolecules

A protein or DNA molecule is a polymer buffeted by thermal noise, so its
behaviour is statistical. An unfolded chain behaves like a **random coil** whose
size scales as $R \sim b\,N^\nu$ with the number of segments $N$; an ideal chain
has $\nu = 1/2$, a swollen self-avoiding one $\nu \approx 3/5$.

**Folding** is the search across a rugged free-energy landscape for the native
minimum — Levinthal's paradox (too many conformations to search blindly) is
resolved by a **funnelled** landscape that channels the chain downhill. Cooperative
folding often looks **two-state**, switching sharply with temperature or
denaturant like a sigmoidal transition, with stability set by the balance of
chain entropy against favourable contacts.

The fraction folded follows a Boltzmann competition, $f = 1/(1 + e^{\Delta G/k_B T})$,
sharp because $\Delta G$ aggregates many small interactions.

```plot
{"title": "Two-state folding transition", "xLabel": "denaturant / temperature (a.u.)", "yLabel": "fraction unfolded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "cooperative unfolding", "color": "#16a34a"}]}
```

The steep sigmoid is cooperativity made visible — folding is nearly all-or-none.

**Next:** simulating and predicting structure with computation and AI.
