# 1P*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study

Author: Hiro A.H (`hiro@ideomind.org`)  
ORCID: https://orcid.org/0009-0005-7786-9542  
Version: 1.0 (December 25, 2026)  
License: CC BY 4.0 (paper, LaTeX source, figures, docs) / MIT (Python scripts). See `LICENSE`.

This archive contains the 1P* preprint PDF, full LaTeX source, standalone Python 3 verification and numerical scripts, captured script outputs, and SHA-256 checksums.

## Files

- `1p_star_protocol.pdf`: 46-page preprint manuscript.
- `1p_star_protocol.tex`: Complete LaTeX source (builds with `pdflatex`, TeX Live >= 2022).
- `verify_1p_star_fsm.py`: Bounded BFS model checker for the 1P* abstract state machine (Suites A-F: core 3-tier FSMs, concurrent Init CAS, round progression, rollback controls, striped OWC pool, and `PresenceSignal` / `h_init` binding).
- `reproduce_1p_star_math.py`: Numerical calculator and assertion script reproducing the paper's tables and analytical bounds.
- `verify_outputs.txt`: Captured stdout from running both Python scripts.
- `LICENSE`: License terms for the manuscript (CC BY 4.0) and scripts (MIT).
- `CITATION.cff`: Citation metadata.
- `SHA256SUMS.txt`: SHA-256 checksums for all files in this archive.

## Running the Scripts & Building the PDF

Requires Python >= 3.10 (standard library only) and TeX Live >= 2022.

1. Check file integrity:
   ```bash
   sha256sum -c SHA256SUMS.txt
   ```
2. Run the numerical assertions:
   ```bash
   python3 reproduce_1p_star_math.py
   ```
3. Run the bounded FSM model checker:
   ```bash
   python3 verify_1p_star_fsm.py --option both --pp-mode both --d-max 6
   ```
4. Rebuild the PDF from source (3 passes for cross-references):
   ```bash
   pdflatex -interaction=nonstopmode -halt-on-error 1p_star_protocol.tex
   pdflatex -interaction=nonstopmode -halt-on-error 1p_star_protocol.tex
   pdflatex -interaction=nonstopmode -halt-on-error 1p_star_protocol.tex
   ```

## BibTeX

```bibtex
@misc{hiro2026onepstar,
  author       = {Hiro A.H},
  title        = {{1P*}: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study},
  year         = {2026},
  month        = dec,
  version      = {1.0},
  howpublished = {Preprint (Zenodo / IACR ePrint)},
  note         = {ORCID: 0009-0005-7786-9542}
}
```
