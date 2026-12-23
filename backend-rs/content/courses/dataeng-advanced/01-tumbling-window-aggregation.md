# Stream processing groups unbounded events into finite WINDOWS. Here we
# aggregate a stream of events into fixed 60-second tumbling windows by EVENT
# time (handling out-of-order arrivals). Pure builtins.

# Each event: (event_time_seconds, value). Note they arrive OUT OF ORDER.
events = [
    (5, 10), (42, 5), (8, 7),        # window [0,60)
    (75, 3), (61, 8), (119, 4),      # window [60,120)
    (130, 9), (185, 2), (140, 6),    # windows [120,180) and [180,240)
]

window_size = 60

# Assign each event to its tumbling window by event time, then aggregate.
windows = {}
for event_time, value in events:
    window_start = (event_time // window_size) * window_size      # floor to window
    if window_start in windows:
        windows[window_start] = {
            "count": windows[window_start]["count"] + 1,
            "sum": windows[window_start]["sum"] + value,
        }
    else:
        windows[window_start] = {"count": 1, "sum": value}

print("tumbling 60s windows (by event time, despite out-of-order arrival):")
for start in sorted(windows):
    w = windows[start]
    print("  [", start, ",", start + window_size, ") -> count", w["count"], " sum", w["sum"])
# Bucketing by EVENT time (not arrival order) is what makes the result correct;
# a real engine uses watermarks to decide when each window is safe to emit.
