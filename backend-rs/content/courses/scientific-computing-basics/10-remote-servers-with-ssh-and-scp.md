# Remote servers with SSH and scp

Your data and compute usually live on a **remote server** — a cluster login node
or a cloud VM. **SSH** (Secure Shell) gives you an encrypted terminal on that
machine:

```bash
ssh ana@cluster.uni.edu        # log in, prompts for a password
ssh -p 2222 ana@host           # non-default port
```

Typing a password every time is slow and weak. Use **key-based auth**: generate
a keypair, keep the **private** key secret on your laptop, and copy the
**public** key to the server.

```bash
ssh-keygen -t ed25519          # creates ~/.ssh/id_ed25519(.pub)
ssh-copy-id ana@cluster.uni.edu  # installs your public key there
```

Now SSH logs you in with no password, and tools like `git` and `rsync` work
seamlessly. Move files with `scp` (copy) or `rsync` (efficient, resumable sync):

```bash
scp results.csv ana@host:/data/   # local -> remote
rsync -avP big_dir/ ana@host:/data/big_dir/   # mirror, show progress
```

Run long jobs that survive a disconnect with `tmux` or `screen`, or submit them
to the cluster's scheduler (covered later).

```mermaid
flowchart LR
    L[Laptop: private key] -->|encrypted SSH| S[Server: public key]
    L -.scp / rsync.-> S
```

**Next:** check your knowledge.
