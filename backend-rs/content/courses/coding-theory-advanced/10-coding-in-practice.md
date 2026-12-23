# Coding in practice

Real systems don't pick one code — they **stack** them and tune for the channel.

- **Concatenation.** An *inner* code (often convolutional/Viterbi or LDPC) cleans
  up the raw channel; an *outer* code (often Reed–Solomon) mops up the residual
  errors the inner decoder lets through. CDs, deep-space links and DVB all do this.
- **Soft vs hard decision.** Hard decision quantises each received symbol to 0/1
  before decoding; **soft decision** keeps the analog confidence (an LLR) and feeds
  it to the decoder. Soft decoding is worth roughly **2 dB** — the difference
  between a working and a failing link — so modern decoders (Viterbi, turbo, LDPC)
  are all soft-input.
- **Rate adaptation.** Systems carry a family of code rates and pick one to match
  the current SNR (more coding when the channel is bad, less when it is good),
  often via **puncturing** a low-rate mother code.

```mermaid
flowchart LR
  SRC["data"] --> RS["outer code (RS)"]
  RS --> ILV["interleaver"]
  ILV --> INNER["inner code (LDPC / conv.)"]
  INNER --> MOD["modulator → channel"]
  MOD --> IDEC["soft inner decoder"]
  IDEC --> DILV["de-interleaver"]
  DILV --> RSDEC["outer RS decoder"]
  RSDEC --> OUT["clean data"]
```

Where the codes live today: **5G NR** uses LDPC for data and polar for control;
**Wi-Fi** (802.11n and later) offers LDPC; **storage** uses LDPC in SSDs/flash and
RS in optical media and QR codes; **deep space** still leans on RS + convolutional/
turbo. Every working code sits a measurable gap from the Shannon limit — and the
last 60 years of this subject is the story of closing that gap:

```plot
{"title": "Closing the gap to capacity over the decades (schematic)", "xLabel": "year", "yLabel": "gap to Shannon limit (dB)", "xRange": [1948, 2020], "yRange": [0, 9], "functions": [{"expr": "8.5 - 0.105*(x - 1948)", "label": "frontier codes (trend)", "color": "#2563eb"}], "points": [{"x": 1960, "y": 6.4, "label": "Hamming / RS era", "color": "#94a3b8", "size": 6}, {"x": 1993, "y": 1.9, "label": "turbo", "color": "#dc2626", "size": 6}, {"x": 2009, "y": 0.6, "label": "LDPC / polar", "color": "#16a34a", "size": 6}]}
```

You now have the full arc: from entropy and capacity to the codes that chase it.

**Next:** test what you've learned.
