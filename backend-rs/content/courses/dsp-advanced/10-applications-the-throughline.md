# Applications & the throughline

DSP is invisible infrastructure - it runs inside almost every device you touch.
Here is where the ideas from all three courses land in real systems.

## Real systems, mapped to what you learned

| Application | DSP doing the work |
|-------------|--------------------|
| **Phone call / VoIP** | echo cancellation (LMS), voice codecs (LPC/lattice), noise suppression |
| **Active-noise headphones** | adaptive filtering (NLMS) cancelling ambient noise in real time |
| **WiFi / 5G / LTE** | FFT-based OFDM, matched filtering, channel equalization, synchronization |
| **Music streaming (MP3/AAC)** | filter banks + perceptual coding; the DCT/MDCT |
| **Image / video (JPEG, H.264)** | 2-D DCT, motion-compensated prediction, quantization |
| **Radar / sonar / GPS** | matched filtering and correlation to find faint echoes/codes |
| **MRI / ultrasound / CT** | FFT-based reconstruction from frequency-space data |
| **Speech assistants** | MFCC front-end (FFT + filter bank) feeding a neural net |
| **Industrial / automotive** | vibration spectral analysis, sensor filtering, control loops |
| **Hearing aids** | multiband compression with hard real-time latency limits |

## The throughline

Everything in this track is one short story. **Sample** a signal (respect Nyquist
or pay in aliasing). Describe systems by their **impulse response** and combine
them by **convolution**. Move to the frequency domain with the **z-transform** and
compute it with the **FFT**, mindful of **windowing and leakage**. **Design
filters** - FIR for linear phase, IIR for sharp-and-cheap - and **implement** them
in robust structures at the right sample rate and word length. When the
environment is unknown or changing, let the filter **adapt** (LMS/RLS). Estimate
**spectra** honestly (Welch, AR). Move bits through channels with **matched
filtering, equalization, and synchronization**. Make it run in **real time** on
real hardware. And generalise to **images, wavelets, and learned filters** - where
classical DSP and machine learning meet.

```mermaid
flowchart LR
  SAMPLE["sample (Nyquist)"] --> LTI["LTI + convolution"]
  LTI --> FREQ["z-transform / FFT"]
  FREQ --> DESIGN["filter design (FIR/IIR)"]
  DESIGN --> IMPL["structures, multirate, fixed-point"]
  IMPL --> ADAPT["adaptive + spectral estimation"]
  ADAPT --> APPS["comms, real-time, images, ML"]
```

## Where to go next

The same backbone powers the **Communications**, **Control**, and **Signals**
tracks; the linear algebra of subspace methods links to **Statistics/ML**; and the
hardware side runs straight into **Embedded** and **FPGA** design. Pick a real
signal you care about - your voice, a sensor, an image - and rebuild one block of
this pipeline end to end. The tools (MATLAB and Python with numpy) you have used
all track are exactly the ones practising engineers reach for.

> **Practical insight:** the fastest way to internalise DSP is to **measure and
> plot** at every stage - look at the time signal, then its spectrum, then the
> filtered result. Most real bugs (an alias, a leakage artefact, an unstable
> pole, a fixed-point overflow) are obvious the moment you plot them.

**Next:** the final check.
