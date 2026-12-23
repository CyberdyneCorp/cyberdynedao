
# Publishing reproducible research

The final step is packaging everything so a reader can rebuild your results from
scratch. A modern **reproducibility bundle** ties the threads of this track
together.

```mermaid
flowchart TB
  Repo[Git repo: code + workflow] --> DOI[Archived release: Zenodo DOI]
  Env[Container / Nix / lock file] --> DOI
  DataDOI[Archived data: DOI] --> DOI
  DOI --> Paper[Paper: cites all DOIs + commit]
  Paper --> Reader[Reader rebuilds with one command]
```

Practical components:

- **A one-command rebuild** — Make/Snakemake/Nextflow that regenerates every
  figure and table, run inside the archived container.
- **Persistent identifiers** for code (Zenodo release DOI), data (repository
  DOI) and the paper, cross-linked so each points to the others.
- **Executable artifacts** — Binder, CodeOcean "compute capsules", or Quarto
  manuscripts let reviewers re-run the analysis in the browser without local
  setup.
- **Open licences and preprints** — deposit a preprint (bioRxiv/arXiv) and pick
  an OSI/Creative-Commons licence so others may legally build on the work.

Reproducibility is not an afterthought you add at submission; it is the way you
work throughout — version control, environments, tests, workflows and
provenance — so that publishing it is the easy last step.

**Next:** test what you've learned.
