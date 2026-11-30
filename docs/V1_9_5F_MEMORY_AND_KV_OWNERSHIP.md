# V1.9.5F — Memory, KV and lease ownership

## Checked component plan

The exact component plan was checked before the approved run and remained `378,545,152` bytes, under the `402,653,184`-byte (384 MiB) ceiling by `24,108,032` bytes.

| Component | Planned bytes |
|---|---:|
| `four_source_handoff_envelopes` | 207,496,192 |
| `one_active_eight_expert_cache` | 32,636,928 |
| `one_sequential_suffix_arena` | 67,108,864 |
| `prefix_graph_metadata` | 8,388,608 |
| `two_KV_owners` | 4,194,304 |
| `opaque_workspace` | 8,388,608 |
| `captures` | 12,582,912 |
| `provider_metadata` | 4,194,304 |
| `safety_reserve` | 33,554,432 |


This is a checked bound for the named experiment buffers, not a global allocator cap or total-process/physical-memory guarantee. Four source/handoff envelopes account for `207,496,192` planned bytes. The explicit 32 MiB reserve is retained. Reference and candidate suffix arenas were sequential, not simultaneously resident.

## Observed native/provider resources

| Item | Observation |
|---|---:|
|Selected eight-expert cache payload peak, per token|32,636,928 bytes|
|Fragment leases held during each native evaluation|1,024|
|Maximum outstanding asynchronous loads|2|
|Pending reservation peak|73,728 bytes|
|Per-token source-to-cache bytes|32,636,928 bytes; copied into the selected-expert native path|
|Native suffix arena / context used|53,510,320 / 38,763,952 bytes; reference then candidate sequentially|
|F16 KV, each owner / two-owner peak|2,097,152 / 4,194,304 bytes|
|CPU backend workspace|No direct counter; conservative 8 MiB plan allowance|

The parent held the fresh bounded 51,874,048-byte source quarantine only for this run. It was dropped after both sequential and prefill comparisons. The native candidate held all 1,024 leases until CPU completion/synchronization, captures and context/backend retirement; counters reached zero before the next token and at teardown. The complete per-token prefix-plus-FFN barrier prevented token 1 from consuming an unfinished token 0 state. KV buffers remained owned by the prefix execution between tokens.

## Read-only process observations

The timing helper sampled the immediate Gate B runner every 250 ms: peak working set `167,981,056` bytes and sampled private bytes `127,852,544`. These parent-only values exclude descendants. During each native suffix child, maximum sampled working set was about 127.5 MB and maximum sampled private bytes about 122.6 MB; the native prefix child peaked around 36.2 MB working set. Child and parent samples are separate and overlap in time, so they must not be summed as a measured system peak. Available physical memory at launch was `6,910,377,984` bytes; the 3 GiB prelaunch guard and 1.5 GiB stop guard were not weakened. No full-process or total-system peak was measured, and 4 GiB compliance is not established.

## Cancellation and cleanup

The focused synthetic preflight exercised nine rejection/recovery conditions per token, including cancellation before execution, cancellation during evaluation with leases retained, stale slot generations, wrong projection, provider/shutdown errors, completion cleanup, and wrong expected route/gate guards. All were rejected/recovered with native-live and outstanding-load counters at zero. The learned-weight run itself completed normally with no cancellation or failure. Active OS reads are not claimed to be instantly interruptible; the one bounded attempt completed and all owned workers were reaped.

No raw weight file was persisted. No automatic retry, cache-policy change, replay-cap change, Qwen/chat/runtime modification or Windows setting change occurred.
