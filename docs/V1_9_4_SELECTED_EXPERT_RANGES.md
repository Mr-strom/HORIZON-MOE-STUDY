# V1.9.4 — selected expert range gate

8 November 2026. **Real Gate A selection verified: [16,41,9,20,61,38,5,35]. Gate B separately approved and completed.** All24expert projections below were retrieved once, with the additionally approved fresh router read. Exact ranges come from the verified real manifest and native IDs, not synthetic preflight selections.

The approved V1.8.3 descriptor snapshot establishes layer0 stack geometry:

| Projection | Tensor | Type /shape | Tensor absolute base | Bytes/expert |
|---|---|---|---:|---:|
|gate|blk.0.ffn_gate_exps.weight|Q4_K /[2048,1024,64]|264895008|1179648|
|up|blk.0.ffn_up_exps.weight|Q4_K /[2048,1024,64]|340924960|1179648|
|down|blk.0.ffn_down_exps.weight|Q6_K /[1024,2048,64]|154794528|1720320|

For **actual** selected original ID e, exact start=base+e×bytes/expert; inclusive end=start+bytes−1. Gate/up strides `[144,1152,1179648,75497472]`; down `[210,840,1720320,110100480]`. Each region starts32-byte aligned and contains8192complete256-value quantization blocks including scales/metadata. Projection identities must never be inferred from a local cache slot.

Eight selections require **24 separate projection regions and 32,636,928 bytes** of expert payload (4,079,616/expert). These sizes were derived from metadata before approval, then retrieved and verified in Gate B. The separately approved and preflighted adapter used 128 fragments/expert and 1,024 leases. The prior 48 MiB synthetic plan was not reused; Gate B had a new 256 MiB component ceiling.

`selected_ranges(ids)` validates eight distinct original IDs, actual mixed types, shapes, strides, source offsets/alignment/file bounds and aggregate size. Offline tests exercise all64possible IDs in groups; this is metadata testing, not trained routing. After approved Gate A, the driver may save `selected-expert-proposal.json` from **verified real native IDs**; that document remains a proposal with memory ceiling unset until Gate B review.

## Exact approved Gate B ranges

Same fixed pinned URL as REAL_ROUTER_PLAN. A **fresh router read340392480–340916767,524288bytes** is included because Gate A intentionally retained no raw weights. It must match Gate A's local SHA and reproduce the same native route before any expert GET. This is not covered by exhausted Gate A approval.

| Original expert | Projection | Inclusive start | Inclusive end | Bytes |
|---:|---|---:|---:|---:|
|16|gate|283769376|284949023|1179648|
|16|up|359799328|360978975|1179648|
|16|down|182319648|184039967|1720320|
|41|gate|313260576|314440223|1179648|
|41|up|389290528|390470175|1179648|
|41|down|225327648|227047967|1720320|
|9|gate|275511840|276691487|1179648|
|9|up|351541792|352721439|1179648|
|9|down|170277408|171997727|1720320|
|20|gate|288487968|289667615|1179648|
|20|up|364517920|365697567|1179648|
|20|down|189200928|190921247|1720320|
|61|gate|336853536|338033183|1179648|
|61|up|412883488|414063135|1179648|
|61|down|259734048|261454367|1720320|
|38|gate|309721632|310901279|1179648|
|38|up|385751584|386931231|1179648|
|38|down|220166688|221887007|1720320|
|5|gate|270793248|271972895|1179648|
|5|up|346823200|348002847|1179648|
|5|down|163396128|165116447|1720320|
|35|gate|306182688|307362335|1179648|
|35|up|382212640|383392287|1179648|
|35|down|215005728|216726047|1720320|

**Gate B body cap: 33,161,216 bytes = 32,636,928 expert bytes + 524,288 fresh router bytes.** Approved maximum: 25 logical GETs / 100 HTTP requests including up to three redirects/range; no retries/HEAD/API/other ranges. Transfer deadline 300 seconds, socket timeout 10 seconds. Strict 206/range/file-total/length/HTTPS host checks and durable full-reservation accounting applied across all 25 ranges. No raw checkpoint persisted; parsed reports/receipts were bounded to 8 MiB. Actual Gate A+B body bytes total **33,685,504**, as recorded below.

`scripts/real_moe_plan.py` recomputes and pins the Gate A trace hash, native IDs/weight bits, all25ranges, aggregate bytes and allocation arithmetic; output `artifacts/v1_9_4/gate-b-plan.json`. The plan generator performs no network read. Its saved proposal's `approval=NOT APPROVED` is historical, superseded by the explicit user approval and `gate-b/receipt.json` top-level approval record; it was not treated as a runtime permission token.

Actual Gate B: **33,161,216body bytes,25complete ranges,50HTTP requests including redirects**, all final data responses206. Zero retries/extra reads/weight files. Fresh router SHA/IDs/weights matched Gate A before the24expert requests. Completed Gate A+B total33,685,504body bytes. Per-range local SHA256, start/end, length and original expert/projection identity are preserved in `gate-b/journal.jsonl`, `receipt.json` and the25digest native parity report. No independent per-range cryptographic source authentication is claimed.
