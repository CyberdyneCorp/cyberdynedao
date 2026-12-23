# Light guidance & total internal reflection

A fiber is glass-in-glass: a **core** of refractive index $n_1$ surrounded by a
**cladding** of slightly lower index $n_2 < n_1$. Light that hits the core–cladding
boundary at a shallow enough angle is **totally internally reflected** and bounces
along the core, trapped.

Snell's law sets the threshold. **Total internal reflection** occurs for angles of
incidence beyond the **critical angle** $\theta_c$:

$$\sin\theta_c = \frac{n_2}{n_1}.$$

Light entering the end face is captured only if it falls inside the **acceptance
cone**, summarised by the **numerical aperture**:

$$\mathrm{NA} = \sqrt{n_1^2 - n_2^2} = n_0 \sin\theta_{\max}.$$

A larger index contrast accepts more light but, as we'll see, also lets in more
*modes*. Below, the fraction of light captured grows with NA (more contrast =
wider acceptance cone), then saturates:

```plot
{"title": "Acceptance: captured fraction vs numerical aperture", "xLabel": "numerical aperture NA", "yLabel": "relative captured light", "xRange": [0, 0.5], "yRange": [0, 1.1], "functions": [{"expr": "1 - exp(-12*x*x)", "label": "captured fraction (∝ NA²)", "color": "#2563eb"}], "points": [{"x": 0.14, "y": 0.21, "label": "single-mode NA ≈ 0.14", "color": "#16a34a", "size": 6}, {"x": 0.275, "y": 0.6, "label": "multi-mode NA ≈ 0.275", "color": "#dc2626", "size": 6}]}
```

The ray picture (bouncing rays) is intuitive, but strictly the fiber is a
**waveguide** that supports a discrete set of allowed field patterns — **modes** —
which is where we go next.

**Next:** one mode or many — single-mode vs multi-mode fiber.
