# Optical amplifiers: EDFA & Raman

Before optical amplifiers, every span needed an **electrical repeater** that
detected, retimed and re-transmitted *each* channel — impossible for dozens of
DWDM wavelengths. Optical amplifiers boost **all channels together, in the optical
domain**, and revolutionised long-haul.

**EDFA (Erbium-Doped Fiber Amplifier).** A length of erbium-doped fiber is pumped
at $980$ or $1480\,$nm; the excited erbium ions amplify signals by stimulated
emission right across the **C-band** ($1530$–$1565\,$nm) — exactly the DWDM band.
High gain ($20$–$30\,$dB), transparent to bit rate and format. Its cost: it adds
**ASE noise** (amplified spontaneous emission), so the chain's **OSNR** (optical
signal-to-noise ratio) degrades with every amplifier.

**Raman amplification.** Pump light transfers energy to signal photons via
**stimulated Raman scattering** *in the transmission fiber itself* — distributed
gain that improves OSNR, often combined with EDFAs.

Each span loses $\alpha L$ dB and each amplifier restores it. The OSNR drifts down
in steps along the chain; when it nears the receiver's required value, you've hit
the system reach:

```plot
{"title": "Amplified link: OSNR degrades along the chain (≈ 10·log₁₀ N)", "xLabel": "number of amplifiers N in chain", "yLabel": "OSNR (dB)", "xRange": [1, 16], "yRange": [10, 40], "functions": [{"expr": "37 - 10*sqrt(x)", "label": "OSNR ≈ 37 − 10·log₁₀N (approx)", "color": "#2563eb"}, {"expr": "16", "label": "minimum OSNR for target BER", "color": "#dc2626"}], "points": [{"x": 11, "y": 16, "label": "OSNR floor → reach limit", "color": "#16a34a", "size": 7}]}
```

OSNR, not power alone, becomes the currency of long-haul design: amplifiers fight
loss but slowly spend OSNR.

**Next:** recovering amplitude *and* phase — coherent detection.
