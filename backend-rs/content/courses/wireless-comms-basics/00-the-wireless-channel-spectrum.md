# The wireless channel & spectrum

Wireless communication sends information as **electromagnetic waves** through the
air rather than down a wire. The carrier is a sine wave at some **frequency** $f$;
its **wavelength** is

$$\lambda = \frac{c}{f}, \qquad c \approx 3\times10^8\ \text{m/s}.$$

So 2.4 GHz Wi-Fi has $\lambda \approx 12.5$ cm, while a 600 MHz TV-band signal has
$\lambda \approx 50$ cm. Wavelength drives almost everything: antenna size,
diffraction around buildings, and how far a signal travels.

**The spectrum is the scarce resource.** Frequencies are split into bands and
licensed (cellular, broadcast) or unlicensed (Wi-Fi, Bluetooth). Rough trade-off:

- **Low bands** (sub-1 GHz): travel far, penetrate walls, but little bandwidth → low data rate.
- **Mid bands** (1–6 GHz): the cellular/Wi-Fi workhorse, a balance of range and capacity.
- **High bands** (mmWave, 24–100 GHz): huge bandwidth → fast, but short range and blocked by walls.

The channel is **shared and hostile**: many users, interference, noise, and a
signal that fades as it travels. The rest of this course is about taming it.

**Next:** exactly how fast a signal weakens with distance.
