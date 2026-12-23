# Sensorless control & observers

Encoders and resolvers add cost, wiring, failure points and length to the motor.
**Sensorless control** removes them by *estimating* rotor position and speed from
the electrical measurements the drive already has — phase currents and the known
applied voltages.

Two complementary techniques span the speed range:

- **Back-EMF / flux observers (medium-high speed).** The motor model
  $\;\hat\lambda = \int (v - R\,i)\,dt\;$ reconstructs the stator flux, whose
  angle gives rotor position. A **state observer** (Luenberger or sliding-mode)
  or an **extended Kalman filter** runs the model in parallel with the real motor
  and corrects the estimate using the current error. Robust once there is enough
  back-EMF.
- **Signal injection (zero / low speed).** At standstill the back-EMF vanishes, so
  observers fail. Instead a small high-frequency voltage is **injected** and the
  rotor's magnetic **saliency** (different inductance along $d$ and $q$) modulates
  the response, revealing position even at zero speed.

An observer is itself a feedback loop: predict the state from the model, compare
predicted current to measured current, and feed the error back to drive the
estimate toward truth — the same principle as the bootstrap-free estimators used
across control theory.

Sensorless drives cut cost and improve reliability (no sensor to fail) and are now
standard in appliances, HVAC and many EV auxiliaries; the trade-off is degraded
performance and start-up difficulty at very low speed unless saliency injection is
added.

**Next:** servo drives and the motion profiles they follow.
