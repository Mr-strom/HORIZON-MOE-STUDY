import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { bytes } from './components';
interface SystemReading { age_ms: number; status: string; physical_disk_read_bytes_per_sec: number | null; physical_disk_write_bytes_per_sec: number | null; disk_read_latency_ms: number | null; system_pages_input_per_sec: number | null }
interface Sample { elapsed_ms:number; job_cpu_percent_machine: number | null; job_cpu_time_ms: number | null; worker_private_commit_sum_bytes: number | null; worker_working_set_sum_bytes: number | null; controller_working_set_bytes: number | null; system_available_bytes: number | null; warning: string | null; job_logical_io: {read:number;write:number;other:number} | null; job_page_faults: number | null }
interface Report { state: string; reason: string | null; terminal_count: number; telemetry_samples: Sample[]; peak_observed_working_set_bytes: number | null; minimum_system_available_bytes: number | null; worker: { exit_code: number | null; peak_job_commit_bytes: number; job_commit_bytes: number | null; active_process_ids: number[] } | null; metrics: { load_ms?: number; time_to_first_output_ms?: number; ttft_ms?: number; decode_tokens_per_second?: number; generation_total_ms?: number; usage?: {completion_tokens?: number} } | null }
interface Summary {id:string;case_id:string;state:string;metrics_valid:boolean;elapsed_ms:number;first_output_ms:number|null;decode_tokens_per_sec:number|null;review:string}
interface Suite {active:boolean;cancellation_requested:boolean;case_index:number;total:number;completed:number;current_case:string|null;error:string|null}
interface View {model_path:string;model_bytes:number|null;model_readonly_attribute:boolean|null;enabled:boolean;system:SystemReading;worker:Report|null;benchmark:Suite;history:Summary[];history_error:string|null}
interface ResultDetail {id:string;case:{id:string;prompt:string;expected:string};output:string;state:string;error:string|null;format_review:string;cache_label:string;elapsed_ms:number;metrics:Record<string,unknown>|null;storage:{system_physical_read_bytes:number|null;system_physical_write_bytes:number|null;first_sample_ms:number|null;last_sample_ms:number|null;attribution:string};samples:unknown[];resource_summary:unknown;worker:unknown}
const number = (n: number | null | undefined, suffix = '') => n == null ? 'Unavailable' : `${n.toFixed(2)}${suffix}`;
export function InferencePanel({ enabled, reliability = false }: { enabled: boolean; reliability?: boolean }) {
  const [error, setError] = useState(''); const [view, setView] = useState<View | null>(null); const [pending, setPending] = useState(false); const [detail, setDetail] = useState<ResultDetail|null>(null);
  useEffect(() => { if (!enabled) return; let stopped = false; let timer: number;
    async function poll() { try { const next = await invoke<View>('profiling_view'); if (!stopped) setView(next); } catch(e) { if(!stopped) setError(String(e)); } if (!stopped) timer = window.setTimeout(() => void poll(), 1000); }
    void poll(); return () => { stopped = true; clearTimeout(timer); };
  }, [enabled]);
  if (!enabled) return null;
  const report=view?.worker; const sample=report?.telemetry_samples?.at(-1); const running=report?.terminal_count===0;
  async function action(work:()=>Promise<unknown>){setPending(true);setError('');try{await work();}catch(e){setError(String(e));}finally{setPending(false);}}
  return <section className="diagnostic-section" aria-label="CPU profiling and benchmarks">
    <div className="section-label">CPU PROFILING · QWEN 1.5B</div>
    <p>One worker, four threads, 2,048 context. Normal benchmark cap: 128 output tokens. No generated code is executed.</p>
    <label><input type="checkbox" checked={view?.enabled ?? true} disabled={pending} onChange={e=>void action(()=>invoke('set_profiling',{enabled:e.target.checked}))}/> Monitor resources · about 1 sample/sec</label>
    {view && !view.enabled && <p>Detailed monitoring paused; retained sample figures are historical. Basic job and memory safety continues.</p>}<p role="status">{report?.state ?? 'Model unloaded · ready for explicit request'}</p>{report?.reason && <p>{report.reason}</p>}
    {error && <p role="alert">{error}</p>}
    <dl>
      <div><dt>Current worker CPU</dt><dd>{view?.enabled && running ? number(sample?.job_cpu_percent_machine,'%') : running ? 'Monitoring off' : 'Not running'}</dd></div>
      <div><dt>Worker private commit / WS sum *</dt><dd>{bytes(sample?.worker_private_commit_sum_bytes)} / {bytes(sample?.worker_working_set_sum_bytes)}</dd></div>
      <div><dt>System available RAM (sample)</dt><dd>{bytes(sample?.system_available_bytes)}</dd></div>
      <div><dt>Decode / first output</dt><dd>{number(report?.metrics?.decode_tokens_per_second,' tok/s')} / {number(report?.metrics?.time_to_first_output_ms ?? report?.metrics?.ttft_ms,' ms')}</dd></div>
      <div><dt>System disks read / write</dt><dd>{bytes(view?.system.physical_disk_read_bytes_per_sec)}/s / {bytes(view?.system.physical_disk_write_bytes_per_sec)}/s</dd></div>
    </dl>
    <details><summary>CPU, memory, storage and timing details</summary>
    <dl>
      <div><dt>Model file</dt><dd>{bytes(view?.model_bytes)}</dd></div>
      <div><dt>Model readonly attribute</dt><dd>{view?.model_readonly_attribute == null ? 'Unavailable' : view.model_readonly_attribute ? 'Set' : 'Not set'}</dd></div>
      <div><dt>Inference file access</dt><dd>Read-only handle; denies write/delete while loaded</dd></div>
      <div><dt>Resource sample since launch</dt><dd>{sample ? `${sample.elapsed_ms} ms` : 'Unavailable'}</dd></div><div><dt>Worker CPU / available CPU capacity</dt><dd>{view?.enabled && running ? number(sample?.job_cpu_percent_machine,'%') : running ? 'Monitoring off' : 'Not running'}</dd></div>
      <div><dt>Job process CPU time</dt><dd>{number(sample?.job_cpu_time_ms,' ms')}</dd></div>
      <div><dt>Worker private commit sum</dt><dd>{bytes(sample?.worker_private_commit_sum_bytes)}</dd></div>
      <div><dt>Job committed / peak</dt><dd>{bytes(report?.worker?.job_commit_bytes)} / {bytes(report?.worker?.peak_job_commit_bytes)}</dd></div>
      <div><dt>Worker working-set sum *</dt><dd>{bytes(sample?.worker_working_set_sum_bytes)}</dd></div>
      <div><dt>Observed worker peak sum *</dt><dd>{bytes(report?.peak_observed_working_set_bytes)}</dd></div>
      <div><dt>Controller working set</dt><dd>{bytes(sample?.controller_working_set_bytes)}</dd></div>
      <div><dt>Sampled system available RAM</dt><dd>{bytes(sample?.system_available_bytes)}</dd></div>
      <div><dt>Job page faults (soft + hard)</dt><dd>{sample?.job_page_faults ?? 'Unavailable'}</dd></div>
      <div><dt>Load time</dt><dd>{number(report?.metrics?.load_ms,' ms')}</dd></div>
      <div><dt>Time to first output</dt><dd>{number(report?.metrics?.time_to_first_output_ms ?? report?.metrics?.ttft_ms,' ms')}</dd></div>
      <div><dt>First tokenizer token / intervals</dt><dd>Unavailable · SSE chunks differ</dd></div>
      <div><dt>Decode tokens/sec (server)</dt><dd>{number(report?.metrics?.decode_tokens_per_second)}</dd></div>
      <div><dt>Generation time / tokens</dt><dd>{number(report?.metrics?.generation_total_ms,' ms')} / {report?.metrics?.usage?.completion_tokens ?? 'Unavailable'}</dd></div>
      <div><dt>Job logical I/O read / write</dt><dd>{bytes(sample?.job_logical_io?.read)} / {bytes(sample?.job_logical_io?.write)}</dd></div>
      <div><dt>System physical disks (_Total) read / write</dt><dd>{bytes(view?.system.physical_disk_read_bytes_per_sec)}/s / {bytes(view?.system.physical_disk_write_bytes_per_sec)}/s</dd></div>
      <div><dt>All disks mean read latency</dt><dd>{number(view?.system.disk_read_latency_ms,' ms')}</dd></div>
      <div><dt>System page-ins/sec</dt><dd>{number(view?.system.system_pages_input_per_sec)}</dd></div>
      <div><dt>CPU frequency / temperature</dt><dd>Unavailable · no reliable sensor</dd></div>
      <div><dt>SSD temperature / health</dt><dd>Unavailable · no device probe</dd></div>
      <div><dt>Owned worker exit</dt><dd>{report?.worker?.exit_code != null ? `Confirmed · ${report.worker.active_process_ids.length} active job processes` : 'Not yet measured'}</dd></div>
    </dl></details>
    {sample?.warning && <p role="alert">{sample.warning}</p>}
    <p className="fine-print">* Working-set sums may double-count shared pages. Commit is not physical residency. Controller excludes WebView2 and file cache. Logical I/O includes non-disk transfers. Physical counters cover every app and disk; Horizon-specific physical SSD traffic is unavailable.</p>
    <p className="fine-print">{view?.system.status ?? 'Waiting for counters'} · counter age {view?.system.age_ms ?? 'unknown'} ms. Diagnostics can be paused; basic memory safety remains active. The combined 4 GiB target is unproven.</p>
    {reliability && <button type="button" disabled={!running || pending} onClick={()=>void action(()=>invoke('test_owned_worker_failure'))}>Test owned worker failure</button>}
    <div className="section-label">USER-STARTED BENCHMARK</div>
    <p>Five fixed fresh-context prompts; optional two repeats. Every request reloads and unloads. Windows file cache is not cleared: these are startup / cache-likely relaunches, never proven cold reads.</p>
    <div className="benchmark-actions"><button disabled={pending || view?.benchmark.active || running} onClick={()=>void action(()=>invoke('start_benchmark',{plan:'once'}))}>Run 5 fixed prompts · real CPU</button><button disabled={pending || view?.benchmark.active || running} onClick={()=>void action(()=>invoke('start_benchmark',{plan:'with_repeats'}))}>Run 5 + 2 repeats</button><button disabled={!view?.benchmark.active || pending} onClick={()=>void action(()=>invoke('cancel_benchmark'))}>Cancel benchmark</button></div>
    <p role="status">{view?.benchmark.active ? `${view.benchmark.cancellation_requested ? 'Stopping' : 'Running'} ${view.benchmark.current_case ?? ''} · ${view.benchmark.case_index}/${view.benchmark.total}` : `${view?.benchmark.cancellation_requested ? 'Cancelled' : 'Idle'} · ${view?.benchmark.completed ?? 0} results recorded in last batch`}</p>
    {(view?.benchmark.error || view?.history_error) && <p role="alert">{view.benchmark.error ?? view.history_error}</p>}
    <p className="fine-print">60-second case deadline, 180-second batch deadline. History: at most 12 runs / 4 MiB; original corrupt history is preserved. No arbitrary model, prompt, executable or endpoint input.</p>
    {view?.history.length ? <ul className="benchmark-history">{view.history.map(run=><li key={run.id}><button onClick={()=>void action(async()=>setDetail(await invoke<ResultDetail|null>('benchmark_result',{id:run.id})))}>{run.case_id} · {run.state} · {run.metrics_valid ? number(run.decode_tokens_per_sec,' tok/s') : 'partial / invalid metrics'}</button></li>)}</ul> : <p>No benchmark results yet. Earlier baseline numbers are in the project docs.</p>}
    {detail && <section aria-label="Benchmark result details"><h3>{detail.case.id} · {detail.state}</h3><p>{detail.cache_label}</p><p><strong>Prompt:</strong> {detail.case.prompt}</p><p><strong>Expected:</strong> {detail.case.expected}</p><p>{detail.format_review}</p>{detail.error && <p role="alert">{detail.error}</p>}<pre className="benchmark-output">{detail.output || '(no output)'}</pre><details><summary>Measured JSON and accounting limitations</summary><pre className="benchmark-output">{JSON.stringify({elapsed_ms:detail.elapsed_ms,metrics:detail.metrics,storage:detail.storage,worker:detail.worker,resource_summary:detail.resource_summary,samples:detail.samples},null,2)}</pre></details></section>}
  </section>;
}
