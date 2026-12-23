
# Perceptual encoding & channels

Not all visual channels are read equally well. **Cleveland & McGill** ranked the
*elementary perceptual tasks* by accuracy. For comparing magnitudes the ranking,
best to worst, is roughly:

1. Position on a common scale
2. Position on non-aligned scales
3. Length
4. Angle / slope
5. Area
6. Colour value / saturation, then volume

This is the empirical reason a **dot plot or bar chart beats a pie chart**: a pie
forces the eye to compare angles and areas (tasks 4–5) where a bar uses length and
aligned position (tasks 1–3). Stevens' power law formalises the bias: perceived
magnitude scales as $\psi = k\,I^{a}$, and for area the exponent $a<1$, so big
areas are systematically *underestimated* — a bubble twice the data value looks
far less than twice as big.

```plot
{"title": "Stevens' law: perceived vs actual area", "xLabel": "Actual magnitude", "yLabel": "Perceived magnitude", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "Veridical (ideal)", "color": "#16a34a"}, {"expr": "x^0.7", "label": "Perceived area (a=0.7)", "color": "#dc2626"}]}
```

The practical rule: encode the quantity you most want compared on the *highest*
available channel — position — and reserve weaker channels (colour, size) for
secondary or categorical attributes.

**Next:** using colour without lying.
