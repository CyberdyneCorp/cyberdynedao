# Spread-spectrum clocking keeps the SAME total energy but spreads it over a
# band, so the PEAK in any measurement bin drops. Model the peak reduction vs how
# many measurement bins the energy is spread across. Uses numpy.

import numpy as np

# Total harmonic 'energy' (arbitrary linear units) concentrated, then spread.
total_energy = 1.0

print("spreading the same energy over more measurement bins lowers the PEAK:")
print("spread bins   peak(linear)   peak reduction(dB)")
peak_concentrated = total_energy            # all energy in one bin
for bins in [1, 2, 4, 8, 16, 32]:
    peak = total_energy / bins              # energy spread evenly across 'bins'
    reduction_db = -20.0 * float(np.log10(peak / peak_concentrated))
    print("   %-10d   %.4f         %.1f" % (bins, peak, reduction_db))

print()
# A typical 1% down-spread on a 200 MHz harmonic at 120 kHz RBW:
spread_hz = 0.01 * 200e6        # 1% of 200 MHz = 2 MHz spread
rbw = 120e3                     # CISPR resolution bandwidth
bins = spread_hz / rbw
reduction = 10.0 * float(np.log10(bins))   # ~ power spread over bins
print("1%% down-spread @200MHz, RBW=120kHz -> ~%.0f bins -> ~%.1f dB peak reduction" % (bins, reduction))
print("note: TOTAL energy is unchanged (it just moves); SSC also ADDS jitter.")
