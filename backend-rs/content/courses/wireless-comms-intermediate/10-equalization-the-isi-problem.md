# Equalization & the ISI problem

When you *don't* use OFDM (or the delay spread exceeds the cyclic prefix),
intersymbol interference smears symbols together and the receiver must **undo**
the channel. That job is **equalization**.

The channel acts like a filter $H(f)$ that distorts the signal. An equalizer
applies an inverse-like response $\approx \frac{1}{H(f)}$ to flatten it:

- **Zero-forcing (ZF)** — invert $H(f)$ exactly. Perfect in principle, but where
  the channel has a deep null, $1/H$ blows up and **amplifies noise**.
- **MMSE** — minimise mean-squared error, balancing ISI removal against noise
  enhancement. The practical default.
- **Decision-feedback (DFE)** — subtract the ISI contribution of already-decided
  symbols; powerful but can propagate errors.
- **Adaptive equalizers** track a *changing* channel using **training/pilot**
  symbols the transmitter inserts on a known schedule.

In OFDM the equalizer collapses to a single complex multiply per subcarrier —
which is the whole reason OFDM is so attractive: it turns a hard time-domain
deconvolution into trivial per-tone division.

The fundamental tension is always the same: **remove ISI without blowing up
noise**. That balance, and how it scales with channel conditions, is what
separates a link that just works from one that drops.

**Next:** test what you've learned.
