# Sigma-delta: oversampling & noise shaping

A **sigma-delta ($\Sigma\Delta$)** converter wins resolution with two tricks
instead of precise analog parts.

**1. Oversampling.** Sample far above Nyquist by the **oversampling ratio**
$\mathrm{OSR} = f_s / (2 f_B)$. Quantization noise power is unchanged but now
spread over a much wider band, so only a small slice lands in the signal band —
worth about $\tfrac12\log_2(\mathrm{OSR})$ extra bits on its own.

**2. Noise shaping.** A loop with an integrator and 1-bit quantizer feeds the
error back so it is **high-pass shaped** — pushed up out of the band of interest,
where a digital filter removes it.

```mermaid
flowchart LR
  IN["analog input"] --> SUM["+/- summer"]
  SUM --> INT["integrator (loop filter)"]
  INT --> QNT["1-bit quantizer (comparator)"]
  QNT --> BIT["bitstream out"]
  QNT --> DACFB["1-bit DAC feedback"]
  DACFB --> SUM
  BIT --> DEC["digital decimation filter"]
  DEC --> OUT["high-resolution code"]
```

A first-order loop shapes the noise as $|N(f)| \propto |\sin(\pi f/f_s)|$ — tiny
in-band, large out-of-band where it is harmless:

```plot
{"title": "Noise shaping: quantization noise pushed out of the band", "xLabel": "frequency / (f_s/2)", "yLabel": "noise gain", "xRange": [0, 1], "yRange": [0, 2.2], "functions": [{"expr": "2*sin(1.5708*x)", "label": "shaped noise |2 sin(pi f / fs)|", "color": "#dc2626"}, {"expr": "1+0*x", "label": "flat (un-shaped) noise", "color": "#94a3b8"}], "points": [{"x": 0.1, "y": 0, "label": "signal band (low f)", "color": "#16a34a", "size": 6}]}
```

Higher-order loops shape harder. The result: 16-24 effective bits with a crude
1-bit modulator and a digital **decimation filter** — which is why $\Sigma\Delta$
dominates audio and precision instrumentation. The trade is **speed**: high OSR
means it suits lower-bandwidth signals.

**Next:** the DAC side of the chain — reconstruction and the sinc droop.
