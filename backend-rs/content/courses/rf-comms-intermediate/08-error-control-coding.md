# Error-control coding

Noise will flip bits no matter how clean the link. **Error-control coding** adds
structured **redundancy** so the receiver can *detect* and even *correct* errors
- trading a little rate for a lot of reliability.

## Detect: parity and checksums

Append a **parity bit** so every codeword has an even number of ones; a single
flipped bit breaks parity and is detected (but not located). **CRCs** generalize
this to catch bursts - they guard Ethernet frames, ZIP files, and disk sectors.

## Correct: the Hamming code

Add several parity bits, each checking an overlapping subset of data bits. Their
combined "yes/no" answers form a **syndrome** that points straight at the flipped
bit. The **Hamming(7,4)** code sends 4 data bits as 7 and corrects any single-bit
error:

```mermaid
flowchart LR
  D["4 data bits"] --> ENC["Hamming(7,4) encoder"]
  ENC --> TX["7-bit codeword"]
  TX --> CH["noisy channel"]
  CH --> DEC["decoder: compute syndrome"]
  DEC --> FIX["locate + flip the bad bit"]
  FIX --> OUT["4 data bits recovered"]
```

## Forward error correction (FEC) and coding gain

**FEC** corrects at the receiver with no retransmission - essential for
broadcast and deep space. Stronger codes give more **coding gain**: the same BER
at lower SNR. The effect is to shift the BER waterfall **left** - slide the gain:

```plot
{"title": "Coding gain shifts the BER curve left (slide gain in dB)", "xLabel": "Eb/N0 (dB)", "yLabel": "log10(BER)", "xRange": [0, 12], "yRange": [-7, 0], "grid": true, "controls": [{"name": "g", "range": [0, 6], "value": 3, "label": "coding gain (dB)"}], "functions": [{"expr": "log10(0.5*exp(-pow(10,x/10)/2))", "label": "uncoded", "color": "#94a3b8"}, {"expr": "log10(0.5*exp(-pow(10,(x+g)/10)/2))", "label": "coded", "color": "#2563eb"}]}
```

A code's **rate** is data bits over total bits: Hamming(7,4) is rate $4/7$. Modern
**turbo** and **LDPC** codes operate within a fraction of a dB of the Shannon
limit and protect LTE, 5G, Wi-Fi, and satellite links.

## Interleaving: defeating burst errors

Fading and scratches cause **bursts** of adjacent errors, which overwhelm codes
that fix scattered errors. **Interleaving** shuffles bits before transmission and
unshuffles them after, so a burst is spread into isolated errors the code can
handle - the trick behind CD scratch-resistance and mobile reception.

```matlab
% Code rate of Hamming(7,4)
k = 4; n = 7;
rate = k/n;                        % 0.571
```

```python
k, n = 4, 7
rate = k/n                         # 0.571
```

> **Practical insight:** there is no free lunch - coding spends bandwidth/rate to
> buy reliability. The art is matching code strength to the channel: light coding
> on a clean fiber, heavy LDPC + interleaving on a fading mobile link.

**Next:** see noise corrupt a real constellation - the QAM lab.
