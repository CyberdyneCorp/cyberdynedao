# Wavelets & JPEG2000

The DCT is **global per block**: each coefficient mixes the whole 8×8 patch, so it
can't say *where* a feature is — and block boundaries cause **blocking artifacts**.
The **wavelet transform** fixes both by being **localised in space and frequency**.

A wavelet decomposition splits the image into an **approximation** (low-pass, a
shrunken blurry version) and three **detail** sub-bands (horizontal, vertical,
diagonal high-frequencies). Recurse on the approximation and you get a multi-
resolution **pyramid** — coarse structure plus progressively finer detail.

**JPEG2000** builds on this:

- One whole-image wavelet transform → no 8×8 blocks, so artifacts are gentle
  blur/ringing rather than ugly blocking.
- **Embedded** coding: bits are ordered most-significant-first, so you can truncate
  the stream anywhere for a lower bitrate — **scalable** quality and resolution from
  a single file.
- Built-in **region-of-interest** coding and a lossless mode (reversible transform).

It compresses better at low bitrates and is favoured in medical, cinema (Digital
Cinema Package) and archival imaging — though plain JPEG still dominates the web.

**Next:** from stills to video.
