# Phase modulation (PM)

**Phase modulation (PM)** varies the carrier phase *directly* with the message:

$$s(t) = A_c\cos\!\big(2\pi f_c t + k_p\,m(t)\big).$$

FM and PM are two faces of the same coin — **angle modulation** — and differ only
by an integrator:

- FM = PM of the **integral** of the message ($\text{phase} \propto \int m$).
- PM = FM of the **derivative** of the message ($\text{instantaneous freq} \propto m'$).

So you can build an FM signal by integrating the message and feeding it to a
phase modulator, and vice versa. Both share FM's defining virtue: **constant
envelope**, which means amplitude noise and amplifier nonlinearity barely matter
(you can use efficient saturating Class-C/D amplifiers).

```mermaid
flowchart LR
  MSG["message m(t)"] --> SEL{"FM or PM?"}
  SEL -->|FM| INT["integrate m(t)"]
  SEL -->|PM| DIR["use m(t) directly"]
  INT --> PMOD["phase modulator: φ = k·input"]
  DIR --> PMOD
  PMOD --> OUT["angle-modulated carrier"]
```

The instantaneous frequency of PM is $f_i = f_c + \dfrac{k_p}{2\pi}m'(t)$ — so PM
*emphasizes* fast-changing parts of the message. Pure PM is rarer in broadcasting
but central to **digital** modulation (PSK), where phase carries the bits, and it
is the natural language of the phase-locked loop. Carson's rule applies to PM too,
with the deviation set by the *derivative* of the message.

**Next:** how to make and recover an FM signal.
