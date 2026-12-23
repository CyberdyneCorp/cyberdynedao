# Interleaving & burst errors

Many real channels fail in **bursts** — a scratch on a CD, a fade in a wireless
link, a defect on a disk — clobbering many *consecutive* bits at once. That is the
worst case for a code designed for scattered errors: a single burst can exceed any
one codeword's correction limit.

**Interleaving** defeats bursts by **shuffling** the transmitted order. Write the
codewords into a matrix **by rows**, transmit **by columns**. A burst on the wire
then hits one symbol from *each* codeword instead of many from one — turning a
concentrated burst into the sparse, scattered errors codes handle well. The
receiver de-interleaves before decoding.

```mermaid
flowchart LR
  CW["coded symbols<br/>(row order)"] --> INT["interleaver<br/>(read by columns)"]
  INT --> CH["bursty channel"]
  CH --> DEINT["de-interleaver<br/>(restore row order)"]
  DEINT --> DEC["per-codeword decoder"]
  DEC --> OUT["recovered data"]
```

The cost is **latency and memory** (you must buffer the whole interleaver block),
and a burst longer than the interleaver depth still breaks through — so depth is a
design knob. CDs combine RS + interleaving (CIRC) so a 2.5 mm scratch — thousands
of consecutive bad bits — is fully recoverable. The pairing of a strong symbol
code with an interleaver is a recurring pattern, and it sets up the powerful
**concatenated** and iterative codes of the Advanced track.

**Next:** test what you've learned.
