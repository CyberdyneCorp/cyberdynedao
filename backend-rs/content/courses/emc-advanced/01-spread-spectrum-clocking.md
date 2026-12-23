# Spread-spectrum clocking

EMC limits are measured **per frequency** (in a defined resolution bandwidth), so a
clock's energy concentrated at exact harmonic frequencies produces tall, narrow
**spikes** that poke above the limit. **Spread-spectrum clocking (SSC)** is a clever
trick: instead of reducing the *total* emitted energy, it **spreads** that energy
over a small frequency band so no single frequency bin is as tall.

**How it works.** The clock is **frequency-modulated** by a small amount (typically
**0.5–2%**, often only downward — "down-spread" — to not exceed timing limits), at a
low rate (tens of kHz). A nominally 100 MHz clock instead sweeps over, say,
99–100 MHz continuously. The harmonic that used to sit entirely in one measurement
bin is now **smeared across many bins**, lowering the **peak** reading.

```
without SSC:  ▌            one tall spike at f
with SSC:    ▁▂▃▃▂▁         same energy, spread over a band -> lower peak
```

The peak reduction grows with how widely the energy is spread relative to the
measurement bandwidth — typically **7–15 dB** of attenuation at higher harmonics
(more at higher frequencies, where a fixed % spread covers more absolute Hz). That
can be the difference between failing and passing.

**The honest caveats:**

- **It doesn't reduce total energy** — it just redistributes it. A victim with a
  *wide* bandwidth (e.g. another wideband receiver) sees the same total
  interference; SSC mainly helps against **narrowband** measurement/victims. Some
  regard it as "gaming the measurement," but it's standard and effective for passing
  CISPR-style limits.
- **It adds jitter.** The frequency modulation **is** timing jitter, which can hurt
  high-speed links, audio, or anything clock-sensitive — so SSC is often **disabled**
  on critical clocks (e.g. some SerDes reference clocks) and used on the noisy,
  non-critical ones.
- **Down-spread vs center-spread** — down-spread keeps the max frequency at nominal
  (safe for timing); center-spread gives more reduction but raises the top
  frequency.

SSC is built into most modern clock generators and SMPS controllers as a one-bit
"EMI reduction" feature. The advanced engineer knows **what it really does** (trades
peak emission for jitter, redistributes rather than removes energy), so they enable
it where it helps and avoid it where the jitter would hurt. You'll quantify the peak
reduction next.
