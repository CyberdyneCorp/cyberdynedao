# Video coding: MPEG, H.264 & HEVC

Real codecs wrap intra + inter prediction, transform, quantisation and entropy
coding into a standardised **bitstream**. Frames are grouped into a **GOP** (Group
of Pictures) like `I B B P B B P …`: an I-frame anchors random access, P/B frames
ride on prediction.

The lineage:

- **MPEG-1/2** — gave us I/P/B frames, 8×8 DCT and half-pixel motion; MPEG-2 still
  powers DVD and broadcast TV.
- **H.264 / AVC** — variable block sizes (down to 4×4), quarter-pixel motion,
  multiple reference frames, in-loop **deblocking**, and efficient **CABAC**
  arithmetic coding. Roughly **2×** the efficiency of MPEG-2; ubiquitous on the web.
- **H.265 / HEVC** — quad-tree **coding tree units** up to 64×64, 35 intra directions,
  better motion-vector prediction; ~**2× over H.264** at 4K/HDR. Successors **VP9**,
  **AV1** and **VVC (H.266)** push further (AV1/VVC ~30–50% past HEVC).

Every gain trades **bitrate vs distortion**, formalised as **rate-distortion**: the
encoder minimises $J = D + \lambda R$ (distortion plus $\lambda$ × bits) when choosing
modes. Better codecs push this curve down — same quality for fewer bits:

```plot
{"title": "Rate-distortion: newer codecs shift the curve down-left", "xLabel": "bitrate R (Mbps)", "yLabel": "distortion D (lower = better)", "xRange": [0.5, 10], "yRange": [0, 12], "functions": [{"expr": "10/x", "label": "older codec (MPEG-2)", "color": "#94a3b8"}, {"expr": "6/x", "label": "H.264", "color": "#2563eb"}, {"expr": "3.5/x", "label": "HEVC / AV1", "color": "#16a34a"}]}
```

**Next:** when the features are learned, not designed.
