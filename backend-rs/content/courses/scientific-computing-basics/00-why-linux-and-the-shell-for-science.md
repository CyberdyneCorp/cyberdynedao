# Why Linux and the shell for science

Almost all serious scientific computing runs on **Linux**: HPC clusters,
cloud instances, sequencing-core servers, and the tools of bioinformatics
(`bwa`, `samtools`, `GATK`, `bcftools`) are built for it. The **shell** — most
commonly **Bash** — is a text interface where you type commands and the kernel
runs them. Unlike clicking through a GUI, every shell action is a line of text:
it can be saved, shared, version-controlled, and re-run identically. That is the
seed of **reproducibility**.

The Unix philosophy is *small programs that do one thing well, joined together*.
You rarely use one giant tool; you compose `grep`, `sort`, `cut`, and `awk` into
a pipeline that solves your exact problem.

A command has three parts: the program, its options (flags), and arguments:

```bash
ls -l -h /data/genomes
# program: ls   flags: -l (long) -h (human-readable)   argument: a path
```

Use `man ls` to read any command's manual, or `ls --help` for a quick summary.

```mermaid
flowchart LR
    U[You type a command] --> S[Bash shell parses it]
    S --> K[Linux kernel executes]
    K --> O[Output to terminal]
    O --> U
```

**Next:** navigating the filesystem tree.
