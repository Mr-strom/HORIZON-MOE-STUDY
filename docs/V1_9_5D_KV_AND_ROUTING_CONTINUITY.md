# V1.9.5D — KV and routing continuity

9 November 2026, Asia/Calcutta. **READY FOR APPROVAL — synthetic complete-layer continuity passed; no real two-token execution or new network request.** Source pin `a34de8618b25dfc32ee43749db47d767a9f0a25d`, existing b12015 CPU-only DLLs and dependencies unchanged. Previous learned-weight approvals are exhausted. The original Qwen backend, chats, protected runtimes, 16-evaluation guard, optional workspace and reconstruction fallback are preserved.

## KV ownership and positions

Each native reference/candidate owns one persistent layer0 F16 cache: K `[128,16,256,1]`, V `[256,16,128,1]`,1,048,576 bytes each, **2,097,152 bytes per owner /4,194,304 peak for the two owners**. Real native slot selection/apply, KV stores/views, causal masks, sequence0/cell positions0,1 and F16 conversion/readback are exercised. Token0's stored values remain bit-identical after token1. The new graph/session is reconstructed each evaluation, while the KV owner remains alive. Prefill/recovery use separate fresh KV owners after sequential-owner teardown.

Position0 RoPE is identity; position1 native rotation changed Q by up to **2.16955775**. Minimum token1 probability for attending token0 across heads was **0.0182546936**, positive; current-token attention was also positive. The mask permits only keys0..position and masks future cells. Prefill and sequential stored K/V agree exactly. These two positions do not establish long-context correctness.

Native scheduler compute status plus explicit synchronize precede captures, reset and context destruction. Owned F32 first residual/postnorm states outlive all parent/child handoffs. View tickets require live+completed owners; old A stale-view/premature-release/invalid-capacity/position/replay tests are preserved and were rerun. The16-evaluation guard is unchanged; there is no indefinite graph replay or new guessed cplan ABI.

## Exact routing and weights

The native router independently consumes each token's current post-attention normalized state. All64F32 scores/probabilities and eight original selected IDs/gate bits are captured. A checked `[i32;8]` is supplied to the provider only after bounds/uniqueness checks. The native suffix recomputes the same router and rejects any route-bit discrepancy; an expected ID list is a guard, not a replacement routing algorithm. No synthetic cache prediction or old C expert ID changes the native result.

Each source bank contains the selected learned-shape **synthetic** Q4_K/Q6_K bytes with original expert/role/fragment identities and SHAchecks. Fragment identity is qualified by its immutable source bank and generation. Original IDs map explicitly to temporary local slots0..7. Same expert29 has matching hashes across token sources. Distinct token providers are rebuilt rather than aliasing a stale bank; cross-token cache retention has **not** been added.

1,024 leases are held until synchronous native FFN/reduction/final residual, byte and generation checks, backend/context destruction and return. Thereafter leases release. Every normal/recovered case ends with0native contexts/0pending work. Source corruption, wrong projection, insufficient capacity, queued cancellation, stale generation and postcompute failure tests reject without substitution. Cancellation during CPU evaluation checks1,024 leases remain held. The preserved mode-safe fallback is reconstruction.

## Two-row boundary and cancellation

`HZNTWOD1` wraps the preserved `HZNPFXB1` ten-region parser plus exact index10/1,152-byte Q4_Krow. Total source11,077,888 bytes; framed input11,078,344. The second row is original planned token50280/local slot1; token50279/local slot0 remains distinct. All sizes/roles/types and SHA digests are checked before native use; no arbitrary descriptor/pointer is accepted. Synthetic memory-wire tests cover exact roundtrip, initial wrong ID, corrupted row and truncation. The native prefix's future quarantine mode is compiled but **not executed with learned data**. Current FFN worker intentionally accepts only synthetic data; enabling learned dynamic-token FFNs requires the separate Gate B software/memory review.

Parent ACK is sent only after full suffix success; on exception/timeout/cancellation, both currently owned children are killed/reaped and late output is suppressed. Suffix deadline30seconds; retained-prefix lifetime90seconds including parent waiting. Before native launch require≥3GiB available RAM; sampled pressure below1.5GiB kills the owned child. These are research-process guards, not new UI/Qwen behavior or proof of arbitrary host-failure guarantees. Normal cancellation/abort/recovery paths use synthetic data, never real transfer retries.

See memory plan for conservative component bounds and timings for process samples. No file-backed KV, SSD traffic, OS configuration change, token sampling or full-model claim.
