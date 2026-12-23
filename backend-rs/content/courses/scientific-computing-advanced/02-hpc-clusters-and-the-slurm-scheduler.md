# HPC clusters and the Slurm scheduler

A **High-Performance Computing (HPC)** cluster is hundreds of compute nodes
behind a shared filesystem. You never run heavy work on the **login node**;
instead you submit **batch jobs** to a **scheduler** that queues them and assigns
resources fairly. **Slurm** is the most common scheduler.

A job is a script with `#SBATCH` directives requesting resources:

```bash
#!/bin/bash
#SBATCH --job-name=align
#SBATCH --cpus-per-task=8
#SBATCH --mem=32G
#SBATCH --time=04:00:00
#SBATCH --array=1-100        # 100 independent tasks (one per sample)

module load samtools
bwa mem -t 8 ref.fa reads_${SLURM_ARRAY_TASK_ID}.fq > out.sam
```

Submit and monitor:

```bash
sbatch job.sh        # queue the job
squeue -u $USER      # see your queued/running jobs
sacct -j 12345       # accounting: CPU/memory actually used
scancel 12345        # cancel a job
```

**Job arrays** are the killer feature for genomics — one submission spawns one
task per sample, all running in parallel. Request honestly: ask for too little
memory and the job is killed; too much and it waits longer in the queue and
wastes the allocation. Throughput scales with the nodes you can grab, up to the
serial fraction (Amdahl's law, next lesson).

```mermaid
flowchart LR
    U[sbatch job.sh] --> Q[Slurm queue]
    Q --> S{scheduler assigns}
    S --> N1[node 1]
    S --> N2[node 2]
    S --> N3[node N]
```

**Next:** how much faster can parallelism actually go?
