# Decode a UART byte stream with a finite state machine. The device sends framed
# packets:  [STX] [LEN] [payload...] [CHK]  where CHK is the XOR of the payload.
# We simulate the wire (with one corrupted frame) and run an FSM byte-by-byte,
# the way real firmware parses an interrupt-fed RX buffer. numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

STX = 0x02

# --- Build a byte stream of three frames; the middle one is corrupted. ---
def make_frame(payload, corrupt=False):
    chk = 0
    for b in payload:
        chk ^= b
    if corrupt:
        chk ^= 0xFF                      # break the checksum
    return [STX, len(payload)] + list(payload) + [chk]

stream = []
stream += [0x00, 0x00]                    # idle garbage before sync
stream += make_frame([0x41, 0x42, 0x43])  # "ABC"  -> good
stream += make_frame([0x10, 0x20], corrupt=True)  # bad checksum
stream += make_frame([0x55])              # good
stream = np.array(stream, dtype=int)

# --- FSM parser: WAIT_STX -> READ_LEN -> READ_PAYLOAD -> READ_CHK. ---
state = "WAIT_STX"
length = 0
payload = []
acc_chk = 0
state_trace = []
states = {"WAIT_STX": 0, "READ_LEN": 1, "READ_PAYLOAD": 2, "READ_CHK": 3}
good_frames = []
bad_frames = 0

for b in stream:
    state_trace.append(states[state])
    if state == "WAIT_STX":
        if b == STX:
            state = "READ_LEN"
    elif state == "READ_LEN":
        length = b
        payload = []
        acc_chk = 0
        state = "READ_PAYLOAD" if length > 0 else "READ_CHK"
    elif state == "READ_PAYLOAD":
        payload.append(b)
        acc_chk ^= b
        if len(payload) == length:
            state = "READ_CHK"
    elif state == "READ_CHK":
        if b == acc_chk:
            good_frames.append(bytes(payload))
        else:
            bad_frames += 1
        state = "WAIT_STX"

print("good frames:", [p.decode("ascii", "replace") for p in good_frames])
print("rejected (bad checksum):", bad_frames)

plt.figure(figsize=(9, 3.5))
plt.step(np.arange(len(stream)), state_trace, where="post", color="#2563eb")
plt.yticks(list(states.values()), list(states.keys()))
plt.xlabel("byte index in stream"); plt.title("UART frame parser FSM walking the byte stream")
plt.grid(True, axis="x"); plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Flip corrupt=False on the middle frame: rejected count drops to 0.
#   2. Truncate the stream mid-frame: the FSM safely waits in READ_PAYLOAD.
