import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { errorMessage } from './api';
import { bytes } from './components';
interface Worker { pid: number; active_process_ids: number[]; exit_code: number | null; forced: boolean; job_commit_bytes: number | null; processes: { working_set_bytes: number | null }[] }
interface Report { request_id: string; state: string; output: string; stderr: string; reason: string | null; terminal_count: number; chunks: number; cancel_acknowledged: boolean; worker: Worker | null }
const modes = ['stream','delayed','cooperative','ignore_cancel','crash','invalid','oversized','excessive','flood','hang','no_ready','stderr','tree','wrong_id','duplicate','broken_pipe'];
export function FixturePanel({ enabled }: { enabled: boolean }) {
  const [scenario, setScenario] = useState('stream');
  const [report, setReport] = useState<Report | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const request = useRef<string | null>(null);
  const running = !!report && report.terminal_count === 0;
  useEffect(() => {
    if (!enabled || pending) return;
    let disposed = false;
    let timer: number;
    async function poll() {
      try {
        const next = await invoke<Report | null>('fixture_ipc_status');
        if (!disposed && next && (!request.current || next.request_id === request.current)) { request.current = next.request_id; setReport(next); }
      } catch (e) { if (!disposed) setError(errorMessage(e)); }
      if (!disposed) timer = window.setTimeout(() => void poll(), 250);
    }
    void poll();
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [enabled, pending]);
  async function start() {
    setPending(true); setError(null);
    try { request.current = await invoke<string>('start_fixture_ipc', { scenario }); setReport(null); }
    catch (e) { setError(errorMessage(e)); }
    finally { setPending(false); }
  }
  async function cancel() {
    if (!request.current) return;
    try { await invoke('cancel_fixture_ipc', { requestId: request.current }); }
    catch (e) { setError(errorMessage(e)); }
  }
  return <section className="diagnostic-section fixture-panel" aria-label="Fixture IPC diagnostics">
    <div className="section-label">FIXTURE IPC · TEST ONLY</div>
    <p>No language model is running. This starts a bundled, supervised test executable.</p>
    <label className="field">Harmless test scenario<select aria-label="Fixture scenario" value={scenario} disabled={!enabled || running || pending} onChange={e => setScenario(e.target.value)}>{modes.map(mode => <option key={mode}>{mode}</option>)}</select></label>
    <div className="import-actions"><button disabled={!enabled || running || pending} onClick={() => void start()}>{pending ? 'Starting…' : 'Start fixture'}</button><button disabled={!running} onClick={() => void cancel()}>Cancel fixture</button></div>
    {error && <p role="alert">{error}</p>}
    {report && <><p role="status">{report.state} · {report.chunks} chunks</p><p>{report.reason}</p><dl><div><dt>Worker PID</dt><dd>{report.worker?.pid ?? 'Starting'}</dd></div><div><dt>Worker exited</dt><dd>{report.worker?.exit_code != null ? `Yes · ${report.worker.exit_code}` : 'Not yet confirmed'}</dd></div><div><dt>Active job processes</dt><dd>{report.worker?.active_process_ids.length ?? 'Unknown'}</dd></div><div><dt>Job commit</dt><dd>{bytes(report.worker?.job_commit_bytes)}</dd></div><div><dt>Worker working set</dt><dd>{bytes(report.worker?.processes[0]?.working_set_bytes)}</dd></div></dl><pre aria-label="Fixture structured output">{report.output || '(no output)'}</pre>{report.stderr && <details><summary>Bounded diagnostic stderr</summary><pre>{report.stderr}</pre></details>}<p className="fine-print">Job commit and working set measure different resources. This does not enforce a total 4 GiB Horizon footprint.</p></>}
  </section>;
}
