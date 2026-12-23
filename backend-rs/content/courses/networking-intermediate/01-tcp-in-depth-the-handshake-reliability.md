# TCP in depth

**Opening a connection — the 3-way handshake.** Before data flows, both sides
agree on starting sequence numbers:

```
client → SYN (seq=x)
server → SYN-ACK (seq=y, ack=x+1)
client → ACK (ack=y+1)        ...connection established
```

(Closing uses a similar FIN/ACK exchange.)

**Reliability via sequence & acknowledgement numbers.** Every byte is numbered.
The receiver **ACKs** the next byte it expects. If the sender doesn't get an ACK
within a timeout (or sees **duplicate ACKs**), it **retransmits**. Out-of-order
segments are buffered and reordered. This is how TCP turns the lossy, unordered
IP layer into a clean byte stream.

**Flow control — don't overwhelm the receiver.** Each ACK carries a **receive
window**: "I have room for N more bytes." The sender never has more than a
window's worth of unacknowledged data in flight. A slow receiver shrinks the
window; the sender slows down.

**Sliding window.** Rather than send-one-wait-one (terrible over high latency),
TCP keeps a *window* of bytes in flight, sliding it forward as ACKs arrive — so
throughput depends on **window ÷ round-trip-time**. That ratio, and how the
window grows/shrinks under loss, is the heart of **congestion control** (the
Advanced course). Distinguish the two windows: **flow control** protects the
*receiver*; **congestion control** protects the *network*.
