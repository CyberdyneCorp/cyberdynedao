# Real-time & embedded DSP

An algorithm that works in a notebook is half the job. **Real-time** DSP must
keep up with the data **forever**, within a tight latency and power budget, on
constrained hardware. This is where the elegant math meets the silicon.

## The DSP processor and the MAC

The inner loop of almost all DSP is the **multiply-accumulate**:
$\mathrm{acc} \mathrel{+}= h[k]\,x[n-k]$. DSP processors and modern CPUs build
hardware to do this in **one cycle**, often many in parallel:

- **MAC unit** - multiply and add in a single instruction, with a wide
  accumulator (guard bits) to avoid overflow.
- **SIMD** (NEON, AVX) - one instruction processes a vector of samples at once.
- **Circular buffers** and **zero-overhead loops** - hardware addressing for the
  delay line so no cycles are wasted on bookkeeping.

A direct convolution of $N$ taps over $M$ samples is $N M$ MACs - throughput is
counted in **MACs per second**, and it sets whether your filter fits the budget.
Slide the tap count to see the MAC load (and thus power/clock) climb:

```plot
{"title": "Compute load: MACs per second vs FIR tap count (fs = 48 kHz)", "xLabel": "FIR taps N", "yLabel": "MACs/sec (millions)", "xRange": [0, 256], "yRange": [0, 14], "grid": true, "controls": [{"name": "fs_k", "range": [8, 192], "value": 48, "label": "sample rate (kHz)"}], "functions": [{"expr": "x*fs_k/1000", "label": "N * fs (M MAC/s)"}]}
```

## Block processing and latency

Processing **sample-by-sample** has minimal latency but poor efficiency; processing
in **blocks** (frames) amortises overhead and unlocks the FFT for **fast
convolution** (overlap-add / overlap-save) and SIMD - but a block of $B$ samples
adds $B/f_s$ of **latency**. That trade-off is a hard product constraint: live
monitoring and hearing aids need sub-10 ms; streaming audio can buffer more.

```mermaid
stateDiagram-v2
  [*] --> Fill
  Fill --> Process: block of B samples ready
  Process --> Output: filtered block
  Output --> Fill: next block (latency = B / fs)
```

## Fixed vs floating point on real hardware

Revisiting the Intermediate lesson with a hardware hat on: **fixed-point** DSPs
and MCUs are cheaper and lower power (great for billions of earbuds and sensors)
but need careful scaling; **floating-point** cores and GPUs cost more power but
free you from overflow and scaling headaches. Many chips now do both, and
energy-per-sample is often the real design driver.

```matlab
% Overlap-add fast convolution of a long signal with FIR h.
Nfft = 1024; L = Nfft - length(h) + 1;
H = fft(h, Nfft);
% loop blocks of length L, FFT, multiply by H, ifft, overlap-add ...
```

```python
import numpy as np
Nfft = 1024
h = np.ones(64)/64
L = Nfft - len(h) + 1               # block (hop) length
H = np.fft.rfft(h, Nfft)            # precompute filter spectrum once
# Each block: Y = rfft(block, Nfft) * H; y = irfft(Y); overlap-add the tails.
```

> **Practical insight:** profile the **inner loop** and count MACs before
> optimising anything else - that is where the cycles and the power go. Choose
> block size by your **latency budget**, then use FFT-based fast convolution and
> SIMD to hit throughput.

**Next:** beyond one dimension and into the modern era.
