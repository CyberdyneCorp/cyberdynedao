# Modern deep-learning audio & applications

Deep learning now dominates audio, often by *learning* the front end and model
end to end instead of hand-designing features.

**Representations.** Many models still take a **mel-spectrogram** as input (the
STFT lives on), but **self-supervised** models — **wav2vec 2.0**, **HuBERT**,
**Whisper** — learn powerful representations directly from raw audio with little or
no labelling, then fine-tune for recognition, language ID or keyword spotting.

**Generation.** **Neural vocoders** (WaveNet, HiFi-GAN) and full generative models
produce strikingly natural speech and music; **diffusion** and transformer audio
models generate sound effects, music and singing from text prompts. Voice
**conversion** and cloning recombine the source-filter split with neural nets.

**Tasks that surged with deep learning:**

- **Source separation** — split a mix into stems (vocals, drums) or isolate one
  speaker from a crowd (the "cocktail-party" problem), e.g. Conv-TasNet, Demucs.
- **Speech enhancement / denoising** — far beyond classic spectral subtraction.
- **Sound event detection / audio tagging** — "what is making this sound?"
- **End-to-end ASR & TTS** — the pipelines of the last lessons, now single models.

The throughline of this whole track: **time–frequency analysis, the source-filter
model, and perceptual weighting** remain the conceptual backbone — deep learning
supplies the flexible function that maps between waveform, spectrogram and meaning.
Master the fundamentals and the neural systems become far less mysterious.

**Next:** test what you've learned.
