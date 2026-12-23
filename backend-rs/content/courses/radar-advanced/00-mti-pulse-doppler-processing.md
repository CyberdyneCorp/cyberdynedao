# MTI & pulse-Doppler processing

To dig moving targets out of strong stationary clutter, radar exploits the one
thing that separates them: **Doppler**. Clutter sits near zero Doppler; a moving
target does not.

**Moving-target indication (MTI)** subtracts successive pulses. A single-delay
canceller forms $y[n] = x[n] - x[n-1]$, which **nulls** any echo unchanged between
pulses (clutter) while passing changing echoes. Its frequency response is a
high-pass notch at zero Doppler; a double canceller deepens the notch.

**Pulse-Doppler** processing goes further: collect a coherent burst of $M$ pulses
and run an **FFT across the pulses** (slow time) for each range cell. This sorts
echoes into **Doppler bins**, simultaneously rejecting clutter and *measuring*
velocity, with a Doppler resolution of $1/T_d$ (the dwell rule from before).

```mermaid
flowchart LR
    ADC[Digitised echoes] --> RC[Range compression / matched filter]
    RC --> RD[Build range × pulse data cube]
    RD --> DF[Doppler FFT across pulses]
    DF --> CL[Clutter / zero-Doppler rejection]
    CL --> CFAR[CFAR detection]
    CFAR --> RDMAP[Range-Doppler map]
    RDMAP --> TR[To tracker]
```

Two artefacts must be managed. **Blind speeds**: targets whose Doppler is a
multiple of the PRF alias onto the clutter notch and vanish — dodged by
**staggering the PRF** (multiple PRFs so a target blind at one is visible at
another). **Range-Doppler ambiguity**: high PRF gives clean Doppler but ambiguous
range, low PRF the reverse — medium-PRF schemes resolve both by combining bursts.

**Next:** synthesising a giant antenna to image the ground.
