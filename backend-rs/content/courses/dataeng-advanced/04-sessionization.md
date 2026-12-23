# Session windows group a user's events into 'sessions' that end after a gap of
# inactivity (e.g. 30 min) — key for product analytics. Compute sessions from a
# stream of (user, timestamp) events. Pure builtins.

# Events as (user, event_time_seconds). Unsorted, multiple users interleaved.
events = [
    ("ada", 100), ("bob", 105), ("ada", 200), ("ada", 2000),
    ("bob", 300), ("ada", 2100), ("bob", 5000), ("ada", 2300),
]

gap = 1800        # 30 minutes of inactivity ends a session

# Group events per user, then walk each user's sorted timeline splitting on gaps.
by_user = {}
for user, ts in events:
    if user in by_user:
        by_user[user] = by_user[user] + [ts]
    else:
        by_user[user] = [ts]

print("sessions (gap =", gap, "s):")
for user in sorted(by_user):
    times = sorted(by_user[user])
    sessions = []
    start = times[0]
    last = times[0]
    count = 1
    for ts in times[1:]:
        if ts - last > gap:
            sessions.append((start, last, count))     # close current session
            start = ts
            count = 1
        else:
            count = count + 1
        last = ts
    sessions.append((start, last, count))             # close final session
    print(" ", user, "->", len(sessions), "session(s):")
    for s_start, s_end, n in sessions:
        print("      [", s_start, "..", s_end, "]  events:", n, " duration:", s_end - s_start, "s")
