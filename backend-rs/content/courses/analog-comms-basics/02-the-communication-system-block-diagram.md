# The communication-system block diagram

Every analog link, from an AM broadcast to a walkie-talkie, follows the same
chain. The **transmitter** turns a message into a signal suited to the channel;
the **channel** carries it (and corrupts it); the **receiver** recovers the
message:

```mermaid
flowchart LR
  SRC["source: voice / music"] --> MOD["modulator: shift to carrier fc"]
  MOD --> PA["power amplifier"]
  PA --> CH["channel: air / cable"]
  CH --> RX["RX front end: filter + amplify"]
  RX --> DEM["demodulator: recover m(t)"]
  DEM --> SINK["sink: speaker"]
  NOISE["noise + interference"] --> CH
```

The key blocks:

- **Modulator** — impresses the message $m(t)$ onto a high-frequency carrier
  $c(t) = A_c\cos(2\pi f_c t)$ so it can radiate efficiently from an antenna
  (antennas need to be a sizeable fraction of a wavelength).
- **Channel** — adds **noise** (random thermal fluctuation), **attenuation**, and
  sometimes interference and fading.
- **Demodulator** — undoes the modulation to recover $m(t)$ at the far end.

Two figures of merit recur: the **bandwidth** the scheme consumes and the
**signal-to-noise ratio (SNR)** it delivers. Analog modulation schemes are really
just different trades between those two. Carrier frequency choice ($f_c \gg B$)
keeps the modulated signal a narrow band perched high in the spectrum, so many
stations coexist.

**Next:** the simplest modulation — AM.
