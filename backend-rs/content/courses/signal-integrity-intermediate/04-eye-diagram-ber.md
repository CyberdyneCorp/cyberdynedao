# An eye diagram overlays many bit periods; noise/ISI close the 'eye' and cause
# errors. We build a noisy 2-level (NRZ) signal, measure the eye opening, and
# estimate the bit error rate (BER) at the decision threshold. Uses numpy.

import numpy as np

# A run of bits at two levels (0 V and 1 V), each held for some samples, with
# additive noise and slight ISI (a bit leaks into the next).
bits = np.array([0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1, 1])
samples_per_bit = 8
clean = np.repeat(bits.astype(float), samples_per_bit)

# Add ISI (low-pass smear) by a simple moving average, then noise.
kernel = np.ones(3) / 3.0
smeared = np.convolve(clean, kernel, mode="same")
noise_sigma = 0.12
noise = noise_sigma * np.sin(np.arange(len(smeared)) * 1.7)   # deterministic 'noise' (no RNG)
rx = smeared + noise

# Sample at the centre of each bit and decide against threshold 0.5.
threshold = 0.5
centers = np.arange(samples_per_bit // 2, len(rx), samples_per_bit)
sampled = rx[centers]
decided = (sampled > threshold).astype(int)
errors = int((decided != bits[: len(decided)]).sum())

# Eye opening: smallest margin between a sampled '1' and a sampled '0'.
ones = sampled[bits[: len(sampled)] == 1]
zeros = sampled[bits[: len(sampled)] == 0]
eye_open = float(ones.min() - zeros.max())

print("bits sent    :", list(bits[: len(decided)]))
print("bits decided :", list(decided))
print("sampled 1s: min %.2f   sampled 0s: max %.2f" % (float(ones.min()), float(zeros.max())))
print("vertical eye opening:", round(eye_open, 3), "V", "(OPEN)" if eye_open > 0 else "(CLOSED!)")
print("bit errors:", errors, "of", len(decided), " -> BER ~", round(errors / len(decided), 3))
print("more loss/noise -> smaller eye -> higher BER. Equalization reopens the eye.")
