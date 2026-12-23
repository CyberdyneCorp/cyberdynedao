# Convolutional neural networks

Images have structure: nearby pixels relate, and a cat is a cat wherever it
appears. A **convolution** exploits both. A small **kernel** (say 3×3) slides
over the image computing weighted sums, producing a **feature map** that lights
up where its pattern occurs. Crucially, the *same* kernel is reused everywhere
(**weight sharing**) — so a CNN has far fewer parameters than a dense net and
is **translation-invariant**.

```plot
{"title": "An edge-detector kernel responds at the boundary", "xLabel": "position", "yLabel": "response", "xRange": [-6, 6], "yRange": [-1.2, 1.2], "functions": [{"expr": "tanh(2*x)", "label": "image intensity (an edge)", "color": "#9ca3af"}, {"expr": "4*x*exp(-x*x)", "label": "kernel response (peaks at edge)", "color": "#dc2626"}]}
```

A CNN stacks **conv → ReLU → pooling** blocks. **Pooling** (e.g. max over 2×2)
shrinks the maps, building tolerance to small shifts and growing the *receptive
field* so deeper layers see more of the image. Early layers learn edges and
colours; deeper layers learn textures, parts, then whole objects. This
hierarchy is why CNNs revolutionised computer vision (and they remain strong
for images even in the Transformer era).
