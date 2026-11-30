# Horizon: A Parity-First, Bounded CPU/ggml Study of Staged Sparse-MoE Execution

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24684608.svg)](https://doi.org/10.5281/zenodo.24684608)

**Author:** Rishik P Kumar · **Affiliation:** Independent Researcher  
**Status:** technical report / preprint — not peer reviewed.  
**Paper source:** [`paper/horizon-technical-report.md`](paper/horizon-technical-report.md)  
**PDF:** [`paper/horizon-technical-report.pdf`](paper/horizon-technical-report.pdf)  
**Licence:** paper CC BY 4.0 · code Apache-2.0.

## What this is

A bounded CPU/ggml engineering study of staged sparse Mixture-of-Experts execution, with a parity-first evaluation protocol and an eight-token OLMoE sequence whose 402,432 logits are bit-exact against a pinned llama.cpp reference.

## What this is not

- Not a production SSD-backed MoE assistant.
- Not a demonstration of physical SSD speedup, cold-cache behaviour, or whole-system 4 GiB residency.
- Not a novel algorithm. A source novelty audit found no distinct algorithm.

## Key result

Eight autoregressive OLMoE tokens in one persistent session; all 402,432 logits and 667,648 F32/route values were bit-exact (MaxAbs 0, RMSE 0) against a separate pinned `llama_decode` reference. Total logical reads were 8,647,906,848 B; run time was 58.450818 s.

## Repository layout

| Path | Contents |
|---|---|
| `paper/` | Technical report source and PDF |
| `docs/` | Milestone reports and research boundary |
| `artifacts/` | Bounded acquisition journals and eight-token receipts |
| `crates/horizon-core/` | Rust desktop core |
| `crates/horizon-cache-prototype/` | Standalone sparse-MoE research crate |
| `native-*/` | Native attention, router and seam sources |
| `scripts/` | Acquisition and verification scripts |

## Citation

See [`CITATION.cff`](CITATION.cff). DOI: `10.5281/zenodo.24684608`.

## Licence

Paper: CC BY 4.0. Code: Apache-2.0. See `LICENSE` and `LICENSE-PAPER`.
