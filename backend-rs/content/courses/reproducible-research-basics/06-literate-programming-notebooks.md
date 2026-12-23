
# Literate programming & notebooks

Donald Knuth's **literate programming** interleaves prose, code and output so a
human can read the *argument* and a machine can run it. Modern tools — Jupyter,
R Markdown, Quarto — embody this: narrative, the code that produced a figure,
and the figure itself live in one document.

```mermaid
flowchart LR
  T[Text: explanation] --> C[Code cell]
  C --> O[Output: figure / table]
  O --> T2[Text: interpretation]
```

The danger is **hidden state**: cells run out of order leave variables that
won't exist on a fresh start. The fix is simple and non-negotiable —
*Restart kernel & Run All* before you trust a notebook, and before you commit:

```bash
jupyter nbconvert --to notebook --execute analysis.ipynb
# or, for Quarto:
quarto render report.qmd
```

Because `.ipynb` files store outputs as JSON, they create noisy Git diffs. Strip
outputs before committing (e.g. with `nbstripout`) or keep the heavy analysis in
plain `.py`/`.R` scripts and reserve notebooks for the readable report.

The guiding rule: a notebook should run **top to bottom on a clean kernel** and
give identical results every time.

**Next:** capturing the software environment your code needs.
