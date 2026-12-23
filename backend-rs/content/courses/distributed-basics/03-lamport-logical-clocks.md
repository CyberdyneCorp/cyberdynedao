# Lamport clocks assign each event an integer so that if A happens-before B,
# then timestamp(A) < timestamp(B) — without any synchronised wall clock.
# Rule: increment on every event; on receive, clock = max(local, msg) + 1.

clock = {"P1": 0, "P2": 0, "P3": 0}
mailbox = {}     # message name -> Lamport timestamp stamped at send time

# A fixed schedule of events across three processes.
# (process, kind, message)   kind in {"local","send","recv"}
schedule = [
    ("P1", "local", None),
    ("P1", "send", "m1"),     # P1 sends m1 to P2
    ("P2", "local", None),
    ("P2", "recv", "m1"),     # P2 receives m1
    ("P2", "send", "m2"),     # P2 sends m2 to P3
    ("P3", "recv", "m2"),
    ("P3", "send", "m3"),     # P3 sends m3 back to P1
    ("P1", "recv", "m3"),
    ("P1", "local", None),
]

print("event-by-event Lamport timestamps:")
for proc, kind, msg in schedule:
    if kind == "local":
        clock[proc] = clock[proc] + 1
    elif kind == "send":
        clock[proc] = clock[proc] + 1
        mailbox[msg] = clock[proc]                       # piggyback the timestamp
    else:  # recv
        clock[proc] = max(clock[proc], mailbox[msg]) + 1
    label = msg if msg is not None else "-"
    print("  ", proc, kind, label, "  ->  clock(", proc, ") =", clock[proc])

print("final clocks:", clock)
# Notice the send of m1 has a smaller timestamp than its receive, and the chain
# m1 -> m2 -> m3 has strictly increasing timestamps: causality is preserved.
