
# Synaptic transmission and muscle

At a **chemical synapse**, the AP opens presynaptic **voltage-gated Ca²⁺
channels**; Ca²⁺ triggers SNARE-mediated fusion of vesicles, releasing
neurotransmitter that diffuses across the cleft and binds postsynaptic
receptors. At the **neuromuscular junction**, acetylcholine opens nicotinic
receptors, producing an end-plate potential that fires the muscle AP;
**acetylcholinesterase** then clears the transmitter.

In **skeletal muscle**, the AP spreads down **T-tubules** to the DHP receptor,
which couples to the **ryanodine receptor** of the sarcoplasmic reticulum,
releasing Ca²⁺. Ca²⁺ binds **troponin C**, moving tropomyosin to expose
actin-binding sites; **myosin cross-bridges** then cycle, hydrolysing ATP and
sliding filaments (the **sliding-filament** theory). Force depends on
**sarcomere length** through filament overlap — the length–tension relationship.

```mermaid
flowchart LR
  AP[Motor neuron AP] --> Ca[Ca2+ entry]
  Ca --> ACh[ACh release]
  ACh --> EPP[End-plate potential]
  EPP --> SR[SR Ca2+ release]
  SR --> XB[Cross-bridge cycling] --> F[Force]
```

```plot
{"title": "Skeletal muscle length-tension relationship", "xLabel": "sarcomere length (relative)", "yLabel": "active tension", "xRange": [0,4], "yRange": [0,1.2], "grid": true, "functions": [{"expr": "1 - abs(x-2)/2", "label": "filament overlap", "color": "#16a34a"}]}
```

**Next:** the heart as a pump and cardiac output.
