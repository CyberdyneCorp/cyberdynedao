# Before a signal even reflects, the RC of an interconnect adds DELAY. The Elmore
# delay model estimates the delay of an RC tree as a sum of (resistance to a node)
# x (downstream capacitance). Compute it for a simple RC line split into segments.
# Uses builtins.

# Model a wire as N segments, each with resistance r and capacitance c, driving a
# load cap at the end. Elmore delay to the end node = sum over segments of
# R_upstream_through_segment * C_downstream.
segments = 5
r_seg = 10.0      # ohms per segment
c_seg = 0.2       # pF per segment
c_load = 1.0      # pF load at the far end

# Node k (1..segments) sees resistance = k*r_seg from the source.
# Downstream cap at node k = remaining segment caps + load.
elmore = 0.0
for k in range(1, segments + 1):
    r_to_node = k * r_seg
    downstream_c = (segments - k) * c_seg + c_load + c_seg
    elmore = elmore + r_seg * (((segments - k) * c_seg) + c_load)  # contribution of this seg's R
print("RC line: %d segments, r=%.0f ohm, c=%.1f pF each, load=%.1f pF" % (segments, r_seg, c_seg, c_load))

# Cleaner formulation: delay = sum_i R_i * (sum of caps downstream of i)
total = 0.0
caps = [c_seg] * segments
caps[segments - 1] = caps[segments - 1] + c_load     # add load at the end
for i in range(segments):
    downstream = 0.0
    for j in range(i, segments):
        downstream = downstream + caps[j]
    total = total + r_seg * downstream
print("Elmore delay (R in ohm, C in pF) =", round(total, 2), "ohm*pF =", round(total, 2), "ps")

# Delay grows ~ quadratically with length (more R AND more downstream C) -> why
# long on-chip wires are buffered into segments to break the RC^2 growth.
print("doubling the segments roughly QUADRUPLES delay -> insert buffers/repeaters.")
