# When BOTH ends are mismatched, a step bounces back and forth, each round trip
# adding a smaller reflection -> the 'ringing' on a scope. A lattice diagram tracks
# the accumulating voltage at the load. Simulate it. Uses builtins.

z0 = 50.0
zs = 25.0       # source impedance (mismatched -> re-reflects)
zl = 1e9        # load: open circuit (Gamma_L ~ +1)
vsource = 2.0   # source step (before the source divider)

gamma_s = (zs - z0) / (zs + z0)
gamma_l = (zl - z0) / (zl + z0)
print("Gamma_source =", round(gamma_s, 3), " Gamma_load =", round(gamma_l, 3))

# Initial launched wave: source divider z0/(zs+z0).
launched = vsource * z0 / (zs + z0)
print("initially launched onto the line:", round(launched, 3), "V")
print()

# Track the wave bouncing; accumulate the voltage seen at the load.
wave = launched
v_load = 0.0
print("round   incident    reflect@load   V at load")
for rnd in range(1, 7):
    arrived = wave                      # wave arrives at load
    reflected_l = arrived * gamma_l     # reflects off the load
    v_load = v_load + arrived + reflected_l
    print("  %d     %+.4f      %+.4f       %.4f" % (rnd, arrived, reflected_l, v_load))
    # reflected wave travels back, re-reflects off the source, returns to load
    wave = reflected_l * gamma_s

print()
print("final settled V at load ->", round(v_load, 3), "V (settles to the full step)")
print("each bounce is smaller (|Gamma_s|<1) so the ringing decays. Matching ends removes it.")
