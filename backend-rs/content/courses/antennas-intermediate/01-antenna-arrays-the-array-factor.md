# Antenna arrays & the array factor

A single small element has low gain. Put **many** elements together, feed them
**coherently**, and their waves **add constructively** in some directions and
**cancel** in others — synthesizing a **narrow, high-gain beam** from cheap parts.
This is an **array**, and it's how modern high-performance antennas (radar, 5G,
satellite) are built.

**Pattern multiplication** is the key simplification: the total pattern of an array
of identical elements is

$$ \text{Total pattern} = (\text{Element pattern}) \times (\text{Array Factor}) $$

The **element pattern** is one element's own pattern; the **Array Factor (AF)**
captures the **interference** from the elements' positions and feed phases —
*independent of what the element is*. So you analyze the AF to understand the beam.

For a **uniform linear array** of N equally-spaced (spacing d), equally-fed
elements, with progressive phase shift β between elements:

$$ \text{AF}(\psi) = \frac{\sin(N\psi/2)}{N \sin(\psi/2)}, \qquad \psi = kd\cos\theta + \beta $$

(normalized to 1 at the peak; k = 2π/λ.) Read off its behaviour:

- **Main lobe** where ψ = 0 → all elements in phase → maximum. Steered by **β**
  (next lesson).
- **N − 1 nulls** and **N − 2 side lobes** between main lobes — **more elements →
  more nulls → narrower main beam and higher gain** (gain ≈ N for a uniform array,
  i.e. **+3 dB per doubling**).
- **Grating lobes** — unwanted *extra* main lobes appear if spacing **d > λ/2** (the
  AF repeats). Keeping **d ≤ λ/2** avoids them (the array equivalent of the Nyquist
  rule).

Drag the slider to watch the beam sharpen and nulls multiply as N grows:

```plot
{"title": "Array factor — drag N: more elements ⇒ narrower beam, more nulls", "xLabel": "electrical angle ψ (rad)", "yLabel": "|AF| (normalised)", "xRange": [0.001, 6.2], "yRange": [0, 1.05], "controls": [{"name": "N", "label": "elements N", "range": [2, 12], "step": 1, "value": 4}], "functions": [{"expr": "abs(sin(N * x / 2) / (N * sin(x / 2)))", "label": "|AF(ψ)|", "color": "#2563eb"}]}
```

(The two peaks at ψ→0 and ψ→2π are the main lobe and the first grating lobe; real
arrays keep d ≤ λ/2 so only the main lobe falls in visible angle.)

The array factor and its beamwidth in **MATLAB** (for the MATLAB REPL):

```matlab
N = 8; d = 0.5; k = 2*pi;                 % 8 elements, half-wavelength spacing
theta = linspace(0.5, 179.5, 720)*pi/180;
psi = k*d*cos(theta);                      % broadside (no phase shift)
AF = abs(sin(N*psi/2) ./ (N*sin(psi/2) + 1e-12));
[~, idx] = max(AF);
above = theta(AF >= 0.707) * 180/pi;       % -3 dB points
fprintf('peak at %.1f deg, HPBW ~ %.1f deg\n', theta(idx)*180/pi, max(above)-min(above));
```

The profound idea: **you build a beam out of interference.** By choosing the number
of elements (gain/beamwidth), their spacing (grating lobes), their **phases** (beam
direction — next), and their **amplitudes** (side-lobe level — a *taper*), you
**synthesize** almost any pattern you want from identical cheap elements. You'll
compute and steer an array's pattern next.
