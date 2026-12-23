# Files: create, copy, move, remove

You will constantly reshape your working tree. The essential verbs:

```bash
mkdir -p results/qc      # make directories, -p creates parents as needed
touch notes.txt          # create an empty file / update its timestamp
cp reads.fq backup.fq    # copy; cp -r for whole directories
mv old.txt new.txt       # move OR rename (same operation)
rm temp.txt              # remove a file
rm -r scratch/           # remove a directory and its contents
```

**`rm` is permanent** — there is no recycle bin. A misplaced space, like
`rm -r /  home` instead of `/home`, is catastrophic. Defensive habits: run
`ls` on a glob before `rm` it, and use `rm -i` for interactive confirmation.

Wildcards (globs) let one command act on many files. `*` matches any string,
`?` one character, `[12]` a set:

```bash
ls *.fastq.gz            # all gzipped FASTQ files
cp sample_?.txt backup/  # sample_1.txt, sample_2.txt, ...
```

View files without an editor: `cat` dumps the whole file, `less` pages through
it (`q` to quit), `head -n 20` and `tail -n 20` show the first/last lines —
indispensable for peeking at huge sequencing files.

```mermaid
flowchart LR
    mk[mkdir] --> to[touch / edit]
    to --> cp[cp / mv]
    cp --> rm[rm]
```

**Next:** who can read and run what — permissions.
