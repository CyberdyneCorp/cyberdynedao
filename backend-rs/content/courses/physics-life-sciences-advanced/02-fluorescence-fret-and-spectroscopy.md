
# Fluorescence, FRET and spectroscopy

Fluorescence is the workhorse of modern biology. A fluorophore absorbs a photon,
loses some energy to vibrations (the **Stokes shift**), then re-emits at a longer
wavelength — the basis of GFP imaging and flow cytometry. Excited-state lifetimes
of nanoseconds are read by **FLIM**, and bleaching/blinking statistics underpin
single-molecule counting.

**FRET** (Förster resonance energy transfer) turns a donor-acceptor pair into a
molecular ruler. Transfer efficiency depends steeply on separation,
$$E = \frac{1}{1 + (r/R_0)^6},$$
where $R_0$ (~5 nm) is the Förster radius. The sixth-power dependence makes FRET
exquisitely sensitive over the 2–8 nm range — perfect for reporting protein
conformational changes and binding.

```plot
{"title": "FRET efficiency vs donor-acceptor distance", "xLabel": "distance r (units of R0)", "yLabel": "transfer efficiency E", "xRange": [0.3, 3], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+x^6)", "label": "E = 1/(1+(r/R0)^6)", "color": "#16a34a"}]}
```

The sharp drop near $r = R_0$ is what makes FRET a precise nanometre ruler.

**Next:** watching one molecule at a time.
