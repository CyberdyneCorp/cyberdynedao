# Pipes, redirection and text tools

The shell's superpower is **composition**. Every program reads from *standard
input* (stdin) and writes to *standard output* (stdout) and *standard error*
(stderr). A **pipe** `|` feeds one program's stdout into the next's stdin;
**redirection** sends streams to files.

```bash
command > out.txt     # stdout to a file (overwrite)
command >> out.txt    # stdout appended
command 2> err.log    # stderr to a file
command < in.txt      # read stdin from a file
```

The classic text toolkit:

- `grep PATTERN file` — keep lines matching a (regex) pattern.
- `cut -f2 -d','` — extract column 2 of a comma-separated file.
- `sort` / `uniq -c` — order lines / count unique occurrences.
- `wc -l` — count lines.
- `awk '{print $1, $3}'` — field-aware mini-language.

A real bioinformatics one-liner: count how many reads map to each chromosome:

```bash
samtools view aln.bam | cut -f3 | sort | uniq -c | sort -rn
```

Each stage is simple; the **pipeline** is expressive. Pipes also matter for
performance: data streams through memory rather than writing huge intermediate
files. The data flows left to right:

```mermaid
flowchart LR
    A[samtools view] -->|stdout| B[cut -f3]
    B -->|stdout| C[sort]
    C -->|stdout| D[uniq -c]
    D --> E[sort -rn]
```

**Next:** reaching remote servers over SSH.
