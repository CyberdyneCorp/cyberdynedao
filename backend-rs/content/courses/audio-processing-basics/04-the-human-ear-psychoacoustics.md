# The human ear & psychoacoustics

Audio is meant for a human, and the ear is **not** a flat, linear instrument —
exploiting its quirks is the heart of audio engineering.

**Anatomy in one line.** The outer ear funnels pressure to the eardrum; the
middle-ear bones amplify it; the spiral **cochlea** acts as a bank of tuned
filters, mapping frequency to position (high frequencies at the base, low at the
apex) and firing nerves — a biological spectrum analyser.

**Loudness is frequency-dependent.** Equal physical level does *not* mean equal
perceived loudness. The **equal-loudness contours** show the ear is most
sensitive around $2\!-\!5\,\text{kHz}$ (speech!) and needs much more energy at the low
and high extremes. This stylised "how many dB to sound equally loud" curve dips
in the middle and rises at the edges:

```plot
{"title": "Equal-loudness: dB needed to sound equally loud (stylised)", "xLabel": "log-frequency (arb.)", "yLabel": "level needed (dB)", "xRange": [0, 10], "yRange": [0, 80], "functions": [{"expr": "20 + 0.9*(x-4)^2", "label": "threshold of hearing", "color": "#2563eb"}], "points": [{"x": 4, "y": 20, "label": "most sensitive ~3 kHz", "color": "#dc2626", "size": 7}]}
```

**Pitch and loudness perception are logarithmic.** Doubling frequency raises
pitch by one **octave** regardless of the starting note; loudness tracks dB, not
raw pressure. **Masking** — a loud tone hides a nearby quiet one — is the basis
of MP3 (covered in Advanced). Perception, not physics, decides what matters.

**Next:** the frequency view that makes all of this measurable.
