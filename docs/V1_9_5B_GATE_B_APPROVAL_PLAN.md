# V1.9.5B — Gate B deferred, not authorized

8 November 2026. Gate A passed once after explicit approval. **Original ordered IDs [41,13,6,53,31,18,39,47] now supply the exact24expert-range proposal.** No Gate B network access, real FFN execution or complete-layer claim. This document is preparation, not an approval request or authorization to retrieve more bytes.

Same fixed URL/revision as Gate A in [transfer/memory](V1_9_5B_GATE_A_TRANSFER_AND_MEMORY.md). Exact inclusive metadata-derived ranges:

|Original ID|Gate Q4_K,1179648bytes|Up Q4_K,1179648bytes|Down Q6_K,1720320bytes|
|---:|---|---|---|
|41|313260576–314440223|389290528–390470175|225327648–227047967|
|13|280230432–281410079|356260384–357440031|177158688–178879007|
|6|271972896–273152543|348002848–349182495|165116448–166836767|
|53|327416352–328595999|403446304–404625951|245971488–247691807|
|31|301464096–302643743|377494048–378673695|208124448–209844767|
|18|286128672–287308319|362158624–363338271|185760288–187480607|
|39|310901280–312080927|386931232–388110879|221887008–223607327|
|47|320338464–321518111|396368416–397548063|235649568–237369887|

Machine-readable checked descriptors with original order/layer/type/dimensions/strides: `artifacts/v1_9_5b/gate-a-live/gate-b-proposal.json`. Payload hashes remain unknown; metadata does not verify unread expert bytes.

The approved native route supplied8unique original IDs0..63. The planner verified them and derived three independent source regions each from pinned metadata:

|Projection|Tensor /expert axis|Per-expert type /shape|Bytes|
|---|---|---|---:|
|gate|blk.0.ffn_gate_exps.weight /axis2|Q4_K [2048,1024]|1179648|
|up|blk.0.ffn_up_exps.weight /axis2|Q4_K [2048,1024]|1179648|
|down|blk.0.ffn_down_exps.weight /axis2|Q6_K [1024,2048]|1720320|

For every descriptor: start=tensor absolute base+originalID×stride2, inclusive end=start+projection bytes−1; checked arithmetic, file bounds, original layer/projection/type/strides/block metadata. `real_router_plan.selected_ranges` validated these identities without a payload read. No substitution, reduced top-k or prediction altered selection.

Recalculated from the24actual selected descriptors: payload **32636928bytes**, plus proposed separately approved fresh ten-prefix retrieval **11076736**, giving **43713664bytes/34logicalGETs**, potentially max136HTTPrequests with existing redirect policy. This matches the earlier preliminary estimate because the verified selected layer0layouts share sizes; the actual ranges above were not assumed from that estimate. **No current transfer allowance.** Gate A raw bytes were not retained; hashes/traces are not weights. Fresh prefix must reproduce Gate A hashes/route/bits before any selected-expert request. Any re-read counts again.

Provisional B accounting, still subject to implementation/preflight and separate approval:

|Component|Bytes|
|---|---:|
|Four conservative prefix+expert source/handoff copies|174854656|
|Four unchanged cache shards incl pending/leased payload|32636928|
|One sequential native backing/arena allowance|100663296|
|Graph/scheduler metadata|8388608|
|F16 layer0KV256|2097152|
|CPU workspace allowance|8388608|
|Captures|8388608|
|Provider/lease metadata|4194304|
|Safety/transients|33554432|
|**Plan /proposed384MiBceiling**|**373166592 /402653184**|

Four≤8MiBcache shards,1024fragmentleases,max2globaloutstanding loads are proposed inherited geometry, not newly executed full-layer ownership evidence. Pending/resident/leased payloads share the cache accounting rather than being added repeatedly. Native reference and candidate must be sequential; native backing allowance includes their active packed projections/intermediates, not another simultaneously live full reference bank. Revalidate each category against the eventual combined attention+FFN implementation. No whole-process or4GiBphysical guarantee.

Future implementation must retain all selected projection leases through native CPU completion, preserve exact route/weight bits across graph reconstruction, add mixture to the saved first residual in pinned arithmetic order, and compare every stage. Real prefix+selected FFNs alone are not a full model. A fresh exact Gate B request must list all24ranges, any10prefixre-reads, totalbody/request/deadline/cancellation limits, firm memory ceiling, source integrity limitations and rollback. **Stop after Gate A results and that proposal; do not execute Gate B automatically.**
