# Multipath & delay spread

In any real environment a transmitted pulse reaches the receiver by **many
paths** — direct, plus reflections off buildings, ground and vehicles. Each
copy arrives at a slightly different time and amplitude. The spread between the
first and last meaningful arrival is the **delay spread** $\tau$.

Delay spread matters because it smears symbols into each other:

- If the symbol period $T_s$ is **much longer** than $\tau$, copies overlap
  harmlessly — the channel is **flat**.
- If $T_s$ is **comparable to or shorter** than $\tau$, a symbol's echoes land on
  top of the *next* symbol → **intersymbol interference (ISI)**, the central enemy
  of high-rate wireless.

The matching frequency-domain quantity is the **coherence bandwidth**
$B_c \approx \frac{1}{\tau}$: frequencies closer than $B_c$ fade together
(**flat fading**), while a signal wider than $B_c$ sees different fading across
its band (**frequency-selective fading**).

```mermaid
flowchart LR
  TX["transmitter"] -->|direct, 0 µs| RX["receiver"]
  TX -->|reflection 1, +1 µs| RX
  TX -->|reflection 2, +3 µs| RX
  RX --> DS["delay spread τ ≈ 3 µs → ISI if Ts < τ"]
```

The faster you want to go (shorter $T_s$), the worse ISI gets — motivating OFDM,
which sidesteps it by using *many slow* symbols at once.

**Next:** the statistics of those fading dips.
