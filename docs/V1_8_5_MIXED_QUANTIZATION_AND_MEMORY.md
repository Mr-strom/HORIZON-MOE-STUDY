# V1.8.5 — mixed layout, ownership and memory

5 November2026. Actual component/capacity accounting for the synthetic fixture, **not whole-process committed/private/physical memory**. No4GiB compliance claim.

## Formats, rows and fragments

Q4_K has256 values/144bytes: half d/dmin,12 scale/min bytes,128 packed quant bytes. Q6_K has256 values/210bytes:128 lower-quant bytes,64 higher-quant bytes,16 signed scales, final half d at208. Native quantization/dequantization/block properties and CPU matmul verified these formats. All block bytes, including scales, are hashed/copied together. Native malformed scale/length tests remain in Rust; valid native quantizer output only enters computation.

| Actual-dimension role | Single-expert shape | Native byte strides | Bytes /fragment |
|---|---|---|---:|
|Gate/up Q4_K|[2048,1024,1,1]|[144,1152,1179648,1179648]|1179648 /36864|
|Down Q6_K|[1024,2048,1,1]|[210,840,1720320,1720320]|1720320 /26880|

Each fragment contains32 output rows:32 gate,32 up,64 down fragments,128 total. Tiny profile has8/8/16 fragments (9216/9216/6720bytes),32 total. Both remain below existing64KiB payload,256 descriptors and8MiB cache ceilings. Quantizer row staging explicitly32-byte aligned; native tensor base checked16-byte aligned. Q6_K block210/row840 strides are not each32-byte aligned; canonical packed layout, not padding between rows, is required. Source/cache allocations are never cast to native blocks; direct copies into native owned tensors avoid borrowed-buffer alignment/lifetime claims.

## Boundaries and observations

The sealed synthetic bank binds original layer0/expert3, exact roles, dimensions, quantization types and hashes. Internal fragment keys index a private checked registry; they never become original router IDs. Bundle acquisition requires the complete live-set budget before any requests, uses waves of two, pins acquired fragments and cancels/drains pending work on failure. Immutable bundle borrows cover all dependent native operations, post-execution checks and context destruction. After release/drop, cache workers join and source ownership can disappear; tests verify weak-source expiration. No source replacement/hot reload API was added.

| Observed component | Tiny | Actual dimensions |
|---|---:|---:|
|Quantized immutable backing|254976|4079616|
|Cache payload peak|254976|4079616|
|Pending reservation peak, already inside cache peak|18432|73728|
|Maximum outstanding loads|2|2|
|Bundle fragment leases through compute|32|128|
|Cache misses /hits over12 cases|32 /352|128 /1408|
|Native arena allocated per graph|8388608|8388608|
|Named plan including reserves|17352704|25001984|

Actual profile maximum native arena use4156752bytes, work/scratch-object delta up to5152bytes. These are **within** the8MiB arena, not additional allocations. Reference/candidate arenas are sequential. Candidate native weights4079616bytes are included in arena use; no additional contiguous Rust gather exists. Bank+cache+one arena actual live payload/capacity subtotal16547840bytes (15.78125MiB).

The named plan checks `2*backing +8MiB arena +4MiB report allowance +4MiB reserve +64KiB staging/input/output allowance <=32MiB` before weight allocation. Two snapshots at actual T2 contain98304bytes of F32 output numbers; these belong to the4MiB report/capture allowance, not solely the64KiB staging allowance. Largest transient F32 row8192bytes; aligned packed row≤1152bytes; first-down-row dequantization diagnostic≤4096bytes at actual F1024. Vec→Arc conversion can temporarily duplicate one projection (≤1720320bytes), covered by the unallocated4MiB reserve. Metadata/fragment objects and allocator headers are additional small overhead, not measured malloc peaks. Serialized final report246878bytes; first-case outputs only are retained, other cases keep bounded error/digest summaries.

This is preflight component budgeting plus measured capacities/arena usage, **not a global allocator enforcement mechanism**. DLLs, native thread pools/stacks, allocator overhead and OS/shared physical pages are outside these figures. No process memory sampler or shared-page deduction was performed. Never add cache peak+pending peak or arena capacity+native tensor size to claim a physical total.

Relative to V1.8.4's single gate, backing/cache each increase2899968bytes, combined5799936bytes (5.53125MiB). Arena **capacity stays8MiB**; maximum observed used memory increases from1198832 to4156752bytes, a different metric. More activations/outputs/descriptors add bounded storage. This comparison is component accounting, not proof of process-memory growth.

## Copy accounting

Per actual-profile graph:4079616 weight-copy bytes; reference3 calls, candidate128. Cache population copies4079616 once; later cases hit. Across12 resident/cached pairs:101990400 weight-copy bytes including initial cache load, plus8159232 bytes for row-staging→packed and packed→immutable ownership conversion during bank construction. Tiny corresponding graph/cache volume6374400bytes. Native input writes, hashing scratch, output captures, stage-hash buffers and JSON copies are additional bounded operations, not an instrumented total. No storage/SSD traffic is associated with these synthetic weights.

More copying was necessary than for one projection, but no performance optimization is claimed. CPU durations in raw metrics include one case only per configuration, not a controlled timing study. Mandatory byte/hash/role checks remain; V1.6.3 rescan exemptions were not extended here.
