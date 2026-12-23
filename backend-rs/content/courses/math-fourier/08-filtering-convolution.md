# Filtering & convolution

A **filter** keeps some frequencies and removes others. A **low-pass** filter
smooths (removes high-frequency noise); a **high-pass** sharpens (removes slow
drift); a **band-pass** isolates a range.

In the time domain a (linear, time-invariant) filter is **convolution** with the
filter's **impulse response** $h$:

$$y(t) = (x * h)(t) = \int x(\tau)\,h(t-\tau)\,d\tau.$$

A moving average is the simplest example. Here a clean signal carries
high-frequency noise; turn the noise gain down to watch the low-pass filter
recover the underlying wave:

```plot
{"title": "Low-pass filtering removes high-frequency noise", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 6.283], "yRange": [-1.8, 1.8], "controls": [{"name": "g", "range": [0, 1], "value": 1, "label": "noise let through"}], "functions": [{"expr": "sin(x) + g*0.5*sin(13*x)", "label": "signal + noise", "color": "#94a3b8"}, {"expr": "sin(x)", "label": "after low-pass", "color": "#2563eb"}]}
```

## The frequency response

The clean way to describe a filter is its **gain at each frequency**,
$|H(f)|$. A first-order low-pass passes low frequencies and rolls off past its
**cutoff** $f_c$. Slide the cutoff — everything left of it passes, everything
right is attenuated (this curve is a **Bode plot**):

```plot
{"title": "Low-pass frequency response |H(f)|", "xLabel": "frequency f", "yLabel": "gain", "xRange": [0, 10], "yRange": [0, 1.1], "controls": [{"name": "fc", "range": [0.5, 5], "value": 2, "label": "cutoff fc"}], "functions": [{"expr": "1/sqrt(1 + (x/fc)^2)", "label": "|H(f)|", "color": "#2563eb"}]}
```

**Convolution in time = multiplication in frequency** — the central theorem that
ties this whole course together. Filtering is used everywhere: audio EQ and noise
reduction, image blur/sharpen and edge detection, smoothing sensor data, and the
convolutional layers of a CNN.

**Next:** build a signal pipeline in code.
