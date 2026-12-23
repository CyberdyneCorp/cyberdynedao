# Spectral analysis in practice

The DFT silently assumes your $N$ samples are **one period of a periodic
signal**. Real tones almost never fit a whole number of cycles in your record,
so the DFT sees a **discontinuity** at the wrap-around - and the energy of one
clean tone **smears** across many bins. This is **spectral leakage**.

## Leakage and the picket fence

A tone landing exactly on a bin gives one spike; the same tone shifted half a bin
spreads into a broad smear with tall **side lobes** that can bury a nearby weak
signal. Two effects:

- **Leakage** - energy bleeds into neighbouring bins.
- **Scalloping** (the picket-fence effect) - a tone between bins reads low.

## Windowing: taper the edges

The cure is a **window** $w[n]$: multiply the data by a smooth taper that goes to
zero at both ends, killing the edge discontinuity before the FFT.

$$x_w[n] = w[n]\,x[n], \qquad X_w[k] = \mathrm{DFT}\{x_w[n]\}.$$

It is always a **trade-off**: a tapered window lowers the side lobes (less
leakage) at the cost of a wider main lobe (less ability to separate two close
tones). Slide a Hann-like taper from rectangular (no taper) to fully tapered:

```plot
{"title": "Window shapes: rectangular -> tapered (slide the taper amount)", "xLabel": "sample n (0..1 of the record)", "yLabel": "window weight w[n]", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "amt", "range": [0, 1], "value": 0.5, "label": "taper amount"}], "functions": [{"expr": "1 - amt*0.5*(1 - cos(2*pi*x))", "label": "w[n]"}]}
```

| Window | Side-lobe level | Main lobe | Use |
|--------|-----------------|-----------|-----|
| Rectangular | -13 dB (poor) | narrowest | separating equal-strength close tones |
| Hann | -31 dB | medium | the safe general-purpose default |
| Hamming | -42 dB | medium | speech, communications |
| Blackman | -58 dB | wide | finding a weak tone next to a strong one |
| Flat-top | very low | very wide | accurate amplitude measurement |

## Zero-padding: interpolate the picture

Appending zeros before the FFT does **not** add information or resolution - it
**interpolates** the existing spectrum onto a finer grid, drawing a smoother
curve through the same underlying shape. Useful to read a peak's location more
precisely or to make a nicer plot, but it cannot separate two tones that the
record length cannot resolve.

```mermaid
flowchart LR
  REC["record N samples"] --> WIN["apply window w[n]"]
  WIN --> ZP["zero-pad to Nfft"]
  ZP --> FFT["FFT"]
  FFT --> MAG["|X[k]| in dB"]
```

```matlab
N = 256; fs = 1000;
n = 0:N-1;
x = sin(2*pi*50.3*n/fs);          % off-bin tone -> leakage
w = hann(N)';                     % Hann window
Xw = fft(x.*w, 1024);             % windowed + zero-padded to 1024
mag = 20*log10(abs(Xw)/max(abs(Xw)));
```

```python
import numpy as np
N, fs = 256, 1000
n = np.arange(N)
x = np.sin(2*np.pi*50.3*n/fs)     # off-bin tone -> leakage
w = np.hanning(N)                 # Hann window
Xw = np.fft.fft(x*w, 1024)        # windowed + zero-padded to 1024
mag = 20*np.log10(np.abs(Xw)/np.abs(Xw).max() + 1e-12)
```

> **Practical insight:** default to a **Hann** window for general analysis, a
> **flat-top** when you need accurate amplitudes, and **rectangular** only when
> you must resolve two equal close tones. Always window before you FFT real-world
> data.

**Next:** put it all together - compute a windowed FFT in code.
