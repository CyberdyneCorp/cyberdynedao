# Massive MIMO overcomes mmWave path loss with sheer antenna count: array gain
# grows ~10*log10(N) dB and the beam narrows ~ 1/N (a pencil beam per user).
# Quantify both, and check the gain against a mmWave path-loss penalty. Uses numpy.

import numpy as np

# Half-wave-spaced uniform array: HPBW ~ 0.886 * lambda / (N*d) rad ~ 102/N degrees.
print("massive MIMO (lambda/2 uniform linear array):")
print("  N        array gain(dB)   ~HPBW(deg)")
for n in [1, 4, 16, 64, 128, 256]:
    gain = 10.0 * float(np.log10(n))
    hpbw = 102.0 / n
    print("  %-5d    %8.1f         %8.2f" % (n, gain, hpbw))

print()
# mmWave penalty: extra path loss of 28 GHz vs 3 GHz for the SAME link (FSPL ~ f^2).
f_low = 3e9
f_mmw = 28e9
extra_loss = 20.0 * float(np.log10(f_mmw / f_low))
print("28 GHz vs 3 GHz extra free-space loss: %.1f dB" % extra_loss)
# How many antennas to recover it with array gain at BOTH ends?
# total beamforming gain with N at TX and N at RX ~ 2 * 10log10(N).
for n in [16, 64, 256]:
    recovered = 2.0 * 10.0 * float(np.log10(n))
    print("  N=%-3d at each end -> %.1f dB beamforming gain (%s the %.0f dB penalty)"
          % (n, recovered, "covers" if recovered >= extra_loss else "short of", extra_loss))
print("this is why mmWave NEEDS large arrays: beamforming gain buys back the path loss.")
