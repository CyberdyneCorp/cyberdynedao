# Permissions and ownership

Linux is multi-user, so every file carries an **owner**, a **group**, and a set
of permissions. `ls -l` shows them:

```
-rwxr-xr--  1 ana lab  4096 run.sh
 │└┬┘└┬┘└┬┘    │   │
 │ u  g  o    owner group
 type
```

Three permission classes — **u**ser (owner), **g**roup, **o**thers — each with
**r**ead, **w**rite, **x**ecute bits. For a *file*, `x` means runnable; for a
*directory*, `x` means you may enter it. Each bit is a value — r=4, w=2, x=1 —
so a class digit is their sum: `7 = rwx`, `5 = r-x`, `0 = ---`.

```bash
chmod 755 run.sh    # rwx for owner, r-x for group and others
chmod +x script.sh  # add execute for everyone
chmod u+w,o-r data  # symbolic: owner gains write, others lose read
chown ana:lab file  # change owner and group (often needs sudo)
```

To run your own script: `chmod +x analysis.sh` then `./analysis.sh`. Sensitive
files (an SSH private key) demand `chmod 600` — owner read/write only — or the
SSH client will refuse to use them.

```mermaid
flowchart LR
    F[File] --> U["user (owner): rwx"]
    F --> G["group: r-x"]
    F --> O["others: r--"]
```

**Next:** pipes that build powerful one-liners.
