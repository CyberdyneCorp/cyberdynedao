# Speech synthesis (TTS) overview

**Text-to-speech** is recognition in reverse: text in, natural speech out. It
splits into a **front end** (linguistic analysis) and a **back end** (waveform
generation).

**Front end.** Normalise text ("Dr." → "doctor", "2026" → "twenty twenty-six"),
convert letters to phonemes (**grapheme-to-phoneme**), and predict **prosody** —
the pitch ($f_0$) contour, durations and stress that make speech sound human
rather than robotic.

**Back end — three eras:**

- **Concatenative** — stitch together tiny recorded units from a large database.
  High quality on in-domain text, but brittle at the joins.
- **Statistical parametric (HMM/DSP)** — predict vocoder parameters (LPC-style
  spectral envelope + $f_0$) frame by frame and synthesise. Smooth and tiny, but
  buzzy.
- **Neural** — the modern stack. A sequence model (e.g. **Tacotron**,
  **FastSpeech**) predicts a **mel-spectrogram** from text, and a **neural
  vocoder** (**WaveNet**, **WaveRNN**, **HiFi-GAN**) turns that spectrogram into a
  waveform. Near-human quality, controllable speaker and style.

The common thread is the same source-filter / spectral-envelope picture from the
Intermediate track: TTS predicts a time-varying spectrum (often a mel-spectrogram)
and then reconstructs the waveform. Naturalness now hinges on prosody and the
vocoder — the spectral content is largely solved.

**Next:** sound in real, noisy, echoey spaces.
