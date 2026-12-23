# Sound & acoustics: pressure waves, frequency, decibels

**Sound** is a tiny, fast fluctuation of air pressure travelling outward from a
vibrating source at roughly $343\,\text{m/s}$. A microphone (or your eardrum)
senses that pressure $p(t)$ over time.

The simplest sound is a **pure tone** — a sinusoid

$$p(t) = A\,\sin(2\pi f t),$$

with **amplitude** $A$ (how loud) and **frequency** $f$ in hertz (how high). Humans
hear roughly $20\,\text{Hz}$ to $20\,\text{kHz}$. Here is a $4\,\text{Hz}$ tone (slowed
so you can see the wave) — change the frequency and watch the wave compress:

```plot
{"title": "A pure tone: pressure vs time", "xLabel": "time (s)", "yLabel": "pressure (rel.)", "xRange": [0, 1], "yRange": [-1.2, 1.2], "controls": [{"name": "f", "range": [1, 10], "value": 4, "step": 1, "label": "frequency f (Hz)"}], "functions": [{"expr": "sin(2*pi*f*x)", "label": "p(t) = sin(2π f t)", "color": "#2563eb"}]}
```

Loudness spans a *huge* range of pressures, so we use a logarithmic scale, the
**decibel sound-pressure level**:

$$L = 20\,\log_{10}\!\frac{p_\text{rms}}{p_0}\ \text{dB SPL}, \qquad p_0 = 20\,\mu\text{Pa}.$$

A whisper is about $30\,\text{dB}$, conversation $\approx 60\,\text{dB}$, a rock concert
$\approx 110\,\text{dB}$. Every $+6\,\text{dB}$ **doubles** the pressure; every $+20\,\text{dB}$
multiplies it by ten. The dB is logarithmic because the ear is too — the next
lessons build on that.

**Next:** how we turn that continuous pressure wave into numbers.
