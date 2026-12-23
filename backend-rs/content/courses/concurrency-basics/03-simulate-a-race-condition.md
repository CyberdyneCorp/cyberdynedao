# A race condition: 'counter += 1' is really READ, MODIFY, WRITE. If two threads
# interleave those steps, an update is LOST. We model the interleaving explicitly
# (a schedule) so the bug is deterministic and visible. Pure builtins.

# --- A BAD interleaving: both read before either writes ---
shared = 0
local = {"T1": 0, "T2": 0}
schedule = [
    ("T1", "read"), ("T2", "read"),     # both read shared = 0
    ("T1", "modify"), ("T2", "modify"), # both compute 0 + 1 = 1
    ("T1", "write"), ("T2", "write"),   # both store 1 -> one increment lost
]
for thread, step in schedule:
    if step == "read":
        local[thread] = shared
    elif step == "modify":
        local[thread] = local[thread] + 1
    else:
        shared = local[thread]
    print("  ", thread, step, " shared =", shared, " locals =", local)

print("two increments, but shared =", shared, "(expected 2) -> LOST UPDATE")
print()

# --- An ATOMIC increment: read-modify-write is one indivisible step ---
atomic = 0
for thread in ["T1", "T2"]:
    atomic = atomic + 1            # nothing can interleave inside this step
print("with atomic increments, value =", atomic, "(correct)")
print("the fix: make the critical section atomic (a lock / atomic op)")
