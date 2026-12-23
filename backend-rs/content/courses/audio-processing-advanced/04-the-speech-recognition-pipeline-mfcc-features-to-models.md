# The speech-recognition pipeline: MFCC features to models

**Automatic speech recognition (ASR)** maps a waveform to text. Classic and
modern systems share a front end and differ in the back end:

```mermaid
flowchart LR
  WAV["Speech waveform"] --> FRAME["Frame + window (25 ms / 10 ms hop)"]
  FRAME --> SPEC["FFT → power spectrum"]
  SPEC --> MEL["Mel filter bank (perceptual freq.)"]
  MEL --> LOG["log → DCT → MFCCs"]
  LOG --> AM["Acoustic model (HMM-GMM / DNN / end-to-end)"]
  AM --> LM["Language model + decoder"]
  LM --> TXT["Recognised text"]
```

**Front end — MFCC features.** The classic feature set, **Mel-frequency cepstral
coefficients**:

1. Frame and window the signal (the STFT from the Intermediate track).
2. Take the power spectrum, then sum it into **mel** bands — spaced like the ear,
   fine at low frequency, coarse at high (the **mel scale** $m = 2595\log_{10}(1+f/700)$).
3. Take the **log** (loudness is logarithmic), then a **DCT** to decorrelate —
   the first ~13 coefficients are the MFCCs, a compact, robust description of the
   spectral envelope.

**Back end — the model.** Classic ASR used **HMM-GMM**: hidden Markov models for
the time sequence of phonemes, Gaussian mixtures for the acoustics, plus a
**language model** ($n$-gram) scoring word sequences. Modern systems replace the
acoustics with deep nets and increasingly use **end-to-end** models (CTC,
attention/transformer encoder-decoders) that map audio directly to text, learning
their own features. The front end persists; the back end is where the deep-learning
revolution landed.

**Next:** going the other way — text to speech.
