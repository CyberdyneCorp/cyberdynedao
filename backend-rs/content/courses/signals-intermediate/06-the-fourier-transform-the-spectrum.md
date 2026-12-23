# The Fourier transform & the spectrum

The **Fourier transform** turns a time signal into its frequency content:

$$X(f) = \int_{-\infty}^{\infty} x(t)\,e^{-j 2\pi f t}\,dt.$$

On a computer we use the **DFT**, computed fast by the **FFT** algorithm. The
**magnitude spectrum** $|X(f)|$ shows the strength of each frequency. A
two-tone signal (5 Hz + 20 Hz) shows two clean spikes:

```plot
{"title": "Magnitude spectrum of a 5 Hz + 20 Hz signal", "xLabel": "frequency (Hz)", "yLabel": "|X(f)|", "xRange": [0, 40], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-((x-5)^2)*4) + 0.5*exp(-((x-20)^2)*4)", "label": "|X(f)|"}]}
```

## FFT in both languages

```matlab
fs = 500; t = 0:1/fs:1-1/fs;
x  = sin(2*pi*5*t) + 0.5*sin(2*pi*20*t);
X  = fft(x);
f  = (0:length(x)-1)*fs/length(x);
plot(f, abs(X)/length(x)); xlim([0 40]);
```

```python
import numpy as np
fs = 500; t = np.arange(0, 1, 1/fs)
x  = np.sin(2*np.pi*5*t) + 0.5*np.sin(2*np.pi*20*t)
X  = np.fft.rfft(x)              # real FFT
f  = np.fft.rfftfreq(len(x), 1/fs)
```

Key facts: the spectrum is symmetric for real signals (use `rfft` to keep just
the positive half), bin spacing is $f_s/N$, and the highest representable
frequency is $f_s/2$ (Nyquist again).

> **Convolution theorem:** convolving in time = multiplying spectra. Filtering is
> just shaping $|X(f)|$ — which is exactly the next lesson.

**Next:** run the FFT yourself.
