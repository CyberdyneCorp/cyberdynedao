# Speech production: the source-filter model & formants

Speech analysis rests on one beautifully simple idea, the **source-filter
model**:

```mermaid
flowchart LR
  LUNGS["Lungs (air supply)"] --> SRC["Source: vocal-fold buzz (voiced)\nor turbulent noise (unvoiced)"]
  SRC --> FILT["Filter: vocal tract\n(throat, mouth, lips, nose)"]
  FILT --> OUT["Radiated speech"]
  ART["Tongue / jaw / lips position"] -. shapes .-> FILT
```

- The **source** is excitation. For **voiced** sounds (vowels, "m", "z") the vocal
  folds vibrate, producing a buzz at the **fundamental frequency** $f_0$ (perceived
  pitch) rich in harmonics. For **unvoiced** sounds ("s", "f") it is turbulent
  noise.
- The **filter** is the **vocal tract** — throat, mouth, nasal cavity — an acoustic
  tube whose resonances shape that source. Move tongue, jaw and lips and you change
  the resonances.

Those resonances are the **formants** $F_1, F_2, F_3, \dots$ — peaks in the speech
spectrum that *define which vowel you hear*. "ee", "ah" and "oo" differ almost
entirely by where $F_1$ and $F_2$ sit. Below is a stylised vowel spectrum with
three formant peaks — drag the second formant to morph the vowel:

```plot
{"title": "Vowel spectrum: formants F1, F2, F3 define the vowel", "xLabel": "frequency (rel.)", "yLabel": "spectral magnitude", "xRange": [0, 10], "yRange": [0, 1.2], "controls": [{"name": "f2", "range": [3, 6], "value": 4, "label": "second formant F2"}], "functions": [{"expr": "exp(-6*(x-1)^2) + 0.8*exp(-6*(x-f2)^2) + 0.5*exp(-6*(x-7.5)^2)", "label": "vocal-tract response", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "F1", "color": "#dc2626", "size": 6}, {"xExpr": "f2", "y": 0.8, "label": "F2", "color": "#16a34a", "size": 6}]}
```

This model is why we can separate **what** is said (the filter / formants) from
**who/how** (the source / pitch) — the foundation of LPC, vocoders, recognition
and synthesis in the Advanced track.

**Next:** measuring that source pitch.
