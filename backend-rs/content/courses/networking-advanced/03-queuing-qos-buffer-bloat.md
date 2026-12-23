# Queuing, QoS & buffer bloat

When packets arrive at a router faster than the outbound link can send them,
they **queue**. Queues absorb bursts — but they also add **delay**, and when
full, they **drop** packets (the loss that TCP reacts to).

**Quality of Service (QoS)** prioritises traffic that's delay-sensitive. A voice
call or game needs **low latency** even at the cost of throughput; a file
download is the opposite. QoS mechanisms (priority queues, traffic shaping,
DiffServ marking) let routers serve latency-critical packets first.

**Buffer bloat** is the counterintuitive trap: making router buffers *too big*
hurts. Huge queues mean packets wait a long time instead of being dropped, so
latency balloons (web pages crawl while a download runs) and TCP — which relies
on loss as its congestion signal — gets that signal *late*, overshooting. The
fix is **smarter queue management** that drops/marks early: **AQM** algorithms
like **CoDel** and **FQ-CoDel** keep queues short and latency low.

The key mental shift for advanced networking: **bandwidth is rarely the
bottleneck for interactive apps — latency and queuing are.** A link can have
plenty of capacity yet feel terrible if buffers are bloated or traffic isn't
prioritised. Measuring and controlling *latency under load* matters as much as
raw throughput.
