# Edge detection: gradients, Sobel & Canny

An **edge** is where intensity changes sharply — a boundary between regions. The
maths of "sharp change" is the **gradient**:

$$\nabla f = \left(\frac{\partial f}{\partial x},\, \frac{\partial f}{\partial y}\right),
\qquad |\nabla f| = \sqrt{f_x^2 + f_y^2}.$$

A large gradient magnitude = a likely edge; its direction is perpendicular to the
edge. We estimate $f_x, f_y$ with small derivative kernels — the **Sobel** operator
combines a derivative in one direction with smoothing in the other, so it finds
edges while resisting noise.

The 1-D profile below is a smoothed step (an edge); its derivative spikes exactly
at the transition — that spike is what an edge detector flags:

```plot
{"title": "An edge is a peak in the gradient (derivative of intensity)", "xLabel": "position x", "yLabel": "value", "xRange": [-6, 6], "yRange": [-0.2, 1.1], "functions": [{"expr": "1/(1+exp(-1.5*x))", "label": "intensity profile (a step edge)", "color": "#2563eb"}, {"expr": "exp(-(1.5*x)^2/4)", "label": "gradient magnitude", "color": "#dc2626"}]}
```

The **Canny** detector is the classic pipeline: Gaussian-smooth, compute
gradients, **non-maximum suppression** to thin edges to one pixel, then **double
thresholding + hysteresis** to keep strong edges and only the weak ones connected
to them. The result is clean, connected, single-pixel contours.

```mermaid
flowchart LR
  IMG["Input image"] --> SM["Gaussian smoothing"]
  SM --> GR["Gradient (Sobel): magnitude + direction"]
  GR --> NMS["Non-maximum suppression (thin to 1 px)"]
  NMS --> HYS["Double threshold + hysteresis"]
  HYS --> EDGE["Clean edge map"]
```

**Next:** test what you've learned.
