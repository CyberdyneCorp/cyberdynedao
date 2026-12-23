# Calibration often means fitting a curve that maps a sensor's RAW output to the
# TRUE quantity, using measurements against known standards. Fit a straight line
# (least squares), then use it to correct readings and report the residual error.
# Uses numpy.

import numpy as np

# Calibration points: known reference temperature vs the sensor's raw reading.
ref_temp = np.array([0.0, 25.0, 50.0, 75.0, 100.0])        # true (deg C), from a standard
raw = np.array([0.51, 1.52, 2.49, 3.55, 4.48])             # sensor output (V)

# Fit true = a*raw + b (least squares) -> the calibration coefficients.
a, b = np.polyfit(raw, ref_temp, 1)
print("calibration fit: temp = %.3f * V + %.3f" % (a, b))

# Apply the calibration and check residuals (fit error at each point).
predicted = a * raw + b
residuals = predicted - ref_temp
rms_error = float(np.sqrt(np.mean(residuals ** 2)))
print()
print("  ref(C)   raw(V)   calibrated(C)   residual(C)")
for i in range(len(ref_temp)):
    print("  %5.0f    %.2f     %7.2f         %+.3f" % (ref_temp[i], raw[i], predicted[i], residuals[i]))
print()
print("RMS calibration residual: %.3f C" % rms_error)

# Use the calibration on a NEW raw reading.
new_raw = 3.00
print("new reading %.2f V -> calibrated %.2f C" % (new_raw, a * new_raw + b))
print("the fit removes the sensor's offset/scale (systematic error); residual ~ its")
print("remaining nonlinearity/noise -> part of the measurement uncertainty budget.")
