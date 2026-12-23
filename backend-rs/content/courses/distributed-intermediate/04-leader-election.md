# Leader election

Many designs are far simpler with a **single leader** that sequences all writes
(it sidesteps write conflicts and gives a natural place to order operations). But
the leader can crash — so the cluster must **elect a new one automatically**.
That's **leader election**, and getting it right is what prevents the nightmare of
**split brain** (two nodes both believing they're leader, corrupting data).

**The classic approaches:**

- **Bully algorithm** — when a node notices the leader is gone, it starts an
  election; the **highest-ID** reachable node wins. Simple, lots of messages.
- **Raft-style election** (the modern default) — time is divided into **terms**.
  A follower that hears no **heartbeat** from the leader becomes a **candidate**,
  increments the term, votes for itself, and asks others for votes. A node grants
  **one vote per term**. Win a **majority** → become leader and start sending
  heartbeats.

**Why a majority?** Because any two majorities **overlap**, at most one candidate
can collect a majority in a given term — so you can **never** have two leaders in
the same term. This is the same quorum overlap that makes reads consistent, reused
to make leadership unique.

**Handling ties.** Two candidates can split the vote so neither gets a majority;
the election **times out** and a new term begins. To stop this repeating forever,
Raft uses **randomised election timeouts** so one node almost always wakes first
and wins the next term.

**The crucial safety property:** a leader needs a **majority** to be elected, so a
node on the **minority** side of a network partition **cannot** become leader —
it'll keep trying and failing. This is why a 5-node cluster keeps working when 2
nodes are cut off (the 3-node side elects/keeps a leader) but **halts** if split
3–2 from the minority's view, or 2–2–1 with no majority anywhere. Availability is
deliberately sacrificed to **guarantee a single leader** (a CP choice). You'll
simulate majority-based election next.
