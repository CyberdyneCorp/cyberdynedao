# The 2-D Fourier transform & frequency-domain filtering

Any image can be written as a sum of 2-D sinusoids. The **2-D Discrete Fourier
Transform (DFT)** gives, for each spatial frequency $(u,v)$, how much of that
ripple the image contains:

$$F(u,v) = \sum_{x}\sum_{y} f(x,y)\, e^{-j2\pi(ux/M + vy/N)}.$$

In the **spectrum**: the centre is the DC term (average brightness), **low
frequencies** near the centre carry smooth regions, and **high frequencies** at the
edges carry fine detail and sharp edges. Filtering becomes simple — *multiply* the
spectrum by a mask $H(u,v)$ instead of convolving:

- **Low-pass** keeps the centre → blurs (removes detail/noise).
- **High-pass** removes the centre → sharpens (keeps edges).

Below are the frequency responses of an ideal low-pass and a smoother **Butterworth**
low-pass. The ideal one's hard cutoff causes **ringing**; the gradual one avoids it:

```plot
{"title": "Low-pass frequency responses (cutoff D₀)", "xLabel": "frequency distance D from centre", "yLabel": "gain H", "xRange": [0, 100], "yRange": [0, 1.1], "controls": [{"name": "d0", "range": [10, 80], "value": 35, "label": "cutoff D₀"}], "functions": [{"expr": "1/sqrt(1+(x/d0)^4)", "label": "Butterworth (n=2)", "color": "#2563eb"}, {"expr": "1/sqrt(1+(x/d0)^16)", "label": "near-ideal (sharp)", "color": "#dc2626"}]}
```

The **convolution theorem** ties it together: convolution in space = multiplication
in frequency, so large filters are often faster via the **FFT**.

**Next:** undoing degradation — image restoration.
