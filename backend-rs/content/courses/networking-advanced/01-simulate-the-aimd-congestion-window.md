# Simulate TCP's congestion window: slow-start (double), congestion avoidance
# (+1/RTT), and multiplicative decrease on loss. Watch the sawtooth in numbers.

cwnd = 1.0          # congestion window (in segments)
ssthresh = 16.0     # slow-start threshold
loss_rounds = {6, 13, 19}    # rounds where a loss occurs

history = []
for rnd in range(24):
    history.append(round(cwnd, 1))
    if rnd in loss_rounds:
        ssthresh = max(cwnd / 2.0, 1.0)   # multiplicative decrease
        cwnd = ssthresh                    # resume from the new threshold
    elif cwnd < ssthresh:
        cwnd = cwnd * 2.0                  # slow start: exponential
    else:
        cwnd = cwnd + 1.0                  # congestion avoidance: linear (AIMD)

print("cwnd per round (the 'sawtooth'):")
print(history)
peak = max(history)
print("peak window:", peak, "segments")
print("note: exponential ramp early, linear growth after ssthresh, halving on loss")
