import { useEffect, useRef, useState, type FormEvent } from 'react';
import { restoredSession, sessionSelectionKey } from './sessionSelection';
import { completionLabel } from './completionLabel';
import { InferencePanel } from './InferencePanel';
import { backendSelectionKey, restoredBackend } from './backendSelection';
import { FixturePanel } from './FixturePanel';
import { open } from '@tauri-apps/plugin-dialog';
import { api, errorMessage, native, type PersistenceStatus } from './api';
import { Brand, Icon, MessageBody, Modal, bytes } from './components';
import type { Diagnostics, ModelRecord, Settings, Snapshot, StreamEvent } from './types';

const defaults: Settings = { memory_target_mib: 4096, cpu_threads: 4, context_tokens: 2048, max_output_tokens: 256, theme: 'system' };
const initial: Snapshot = { schema_version: 1, sessions: [], models: [], settings: defaults };
type Dialog = 'models' | 'settings' | 'rename' | 'delete' | null;
export function App() {
  const [state, setState] = useState<Snapshot>(initial);
  const [ready, setReady] = useState(false);
  const [persistence,setPersistence]=useState<PersistenceStatus|null>(null);
  const [reliability, setReliability] = useState(false);
  const [outputLimit,setOutputLimit]=useState(128);
  const [selected, setSelected] = useState<string | null>(null);
  const [model, setModel] = useState('mock');
  const real = model === 'qwen25-coder-1.5b-cpu';
  const allowed = model === 'mock' || real;
  const [profile, setProfile] = useState('quick');
  const [input, setInput] = useState('');
  const [search, setSearch] = useState('');
  const [dialog, setDialog] = useState<Dialog>(null);
  const [title, setTitle] = useState('');
  const [settings, setSettings] = useState(defaults);
  const [diagnostics, setDiagnostics] = useState<Diagnostics | null>(null);
  const [showDiagnostics, setShowDiagnostics] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const [active, setActive] = useState<string | null>(null);
  const [benchmarkBusy,setBenchmarkBusy] = useState(false);
  const activeRef = useRef<string | null>(null);
  const [renderedAck, setRenderedAck] = useState<{request: string; revision: number} | null>(null);
  const [stopping, setStopping] = useState(false);
  const [path, setPath] = useState('');
  const [preview, setPreview] = useState<ModelRecord | null>(null);
  const [modelError, setModelError] = useState<string | null>(null);
  const [modelPending, setModelPending] = useState(false);
  const [follow, setFollow] = useState(true);
  const end = useRef<HTMLDivElement>(null);
  const composer = useRef<HTMLTextAreaElement>(null);
  const session = state.sessions.find(s => s.id === selected);
  const busy = pending || !!active || benchmarkBusy || !!persistence?.unsaved_response;
  const selectedModel = state.models.find(m => m.id === model);
  const report = (e: unknown) => setError(errorMessage(e));
  const refresh = async () => { const next = await api.snapshot(); setState(next); return next; };
  const receive = (event: StreamEvent) => {
    if (event.request_id !== activeRef.current) return;
    setState(previous => ({ ...previous, sessions: previous.sessions.map(s => s.id !== event.session_id ? s : { ...s, messages: s.messages.map(m => m.id !== event.message_id ? m : { ...m, completion:event.completion ?? m.completion, text: event.text, status: event.kind === 'chunk' ? 'streaming' : event.kind }) }) }));
    if (event.revision != null) setRenderedAck({ request: event.request_id, revision: event.revision });
    if (event.kind !== 'chunk') { activeRef.current = null; setActive(null); setStopping(false); }
  };
  // Acknowledge only after React commits the cumulative text update.
  useEffect(() => {
    const ack = renderedAck;
    if (ack) void api.acknowledge(ack.request, ack.revision).catch(() => { /* Stale request or shutdown. */ });
  }, [renderedAck]);
  useEffect(() => {
    let disposed = false; const cleanup: (() => void)[] = [];
    if (!native) return;
    void (async () => {
      try {
        for (const subscribe of [() => api.onStream(receive), () => api.onError(report)]) {
          const unlisten = await subscribe(); if (disposed) { unlisten(); return; } cleanup.push(unlisten);
        }
        const snapshot = await api.snapshot(); if (disposed) return;
        let saved: string | null = null;
        try { saved = localStorage.getItem(backendSelectionKey); } catch { /* Unavailable storage safely defaults to mock. */ }
        setModel(restoredBackend(saved, snapshot.models.map(m => m.id)));
        const testMode=await api.reliabilityMode();setReliability(testMode);if(testMode)setOutputLimit(512);
        let savedSession:string|null=null;try{savedSession=localStorage.getItem(sessionSelectionKey);}catch{/* Optional UI selection. */}
        setState(snapshot);setSelected(restoredSession(savedSession,snapshot.sessions.map(s=>s.id)));setReady(true);
      } catch (e) { if (!disposed) report(e); }
    })();
    return () => { disposed = true; cleanup.forEach(fn => fn()); };
  }, []);
  useEffect(() => { if (ready) { try { localStorage.setItem(backendSelectionKey, model); } catch { /* Selection persistence is optional; chat persistence is native. */ } } }, [ready, model]);
  useEffect(()=>{if(ready){try{if(selected)localStorage.setItem(sessionSelectionKey,selected);else localStorage.removeItem(sessionSelectionKey);}catch{/* Selection storage unavailable. */}}},[ready,selected]);
  useEffect(()=>{if(!native||!ready)return;let stopped=false;let timer:number;async function poll(){try{const info=await api.persistence();if(!stopped)setPersistence(info);}catch(e){if(!stopped)report(e);}if(!stopped)timer=window.setTimeout(()=>void poll(),3000);}void poll();return()=>{stopped=true;clearTimeout(timer);};},[ready]);
  useEffect(() => { document.documentElement.dataset.theme = state.settings.theme; }, [state.settings.theme]);
  useEffect(() => {
    if (!native || !ready || !showDiagnostics) return;
    let disposed = false;
    const poll = async () => { try { const data = await api.diagnostics(); if (!disposed) setDiagnostics(data); } catch { if (!disposed) setDiagnostics(null); } };
    void poll(); const interval = window.setInterval(() => void poll(), 3000);
    return () => { disposed = true; clearInterval(interval); };
  }, [ready, showDiagnostics]);
  useEffect(() => {
    if(!native || !ready) return; let stopped=false;let timer:number;
    async function poll(){try{const status=await api.benchmarkStatus();if(!stopped)setBenchmarkBusy(status.active);}catch{/* Other native errors appear in diagnostics. */}if(!stopped)timer=window.setTimeout(()=>void poll(),1000);}
    void poll();return()=>{stopped=true;clearTimeout(timer);};
  },[ready]);
  useEffect(()=>{if(native && ready)void api.profiling(showDiagnostics).catch(report);},[ready,showDiagnostics]);
  useEffect(() => { if (follow && session?.messages.length) end.current?.scrollIntoView({ behavior: 'instant', block: 'end' }); }, [session?.messages, follow]);
  useEffect(() => {
    const key = (event: KeyboardEvent) => { if (event.key === 'Escape' && activeRef.current && !dialog) void stop(); };
    document.addEventListener('keydown',key); return () => document.removeEventListener('keydown',key);
  });
  async function action(work: () => Promise<void>) { setPending(true); setError(null); try { await work(); } catch (e) { report(e); } finally { setPending(false); } }
  async function newChat() { if (busy) return; await action(async () => { const id = await api.create(); await refresh(); setSelected(id); setInput(''); setFollow(true); }); composer.current?.focus(); }
  async function send(event?: FormEvent) {
    event?.preventDefault(); if (busy || !ready || !input.trim() || !allowed) return;
    const prompt = input; setPending(true); setError(null); setFollow(true);
    let request: string | null = null;
    try {
      const id = selected ?? await api.create(); setSelected(id);
      const ticket = await api.prepare(id,prompt,profile,model,outputLimit);
      request = ticket.request_id; activeRef.current = request; setActive(request); setState(ticket.snapshot); setInput('');
      await api.run(request, real);
    } catch (e) {
      if (request) { try { await api.cancel(request); } catch { /* The controller may already have finished. */ } }
      activeRef.current = null; setActive(null); setStopping(false); setInput(prompt); report(e);
      try { await refresh(); } catch (storageError) { report(storageError); }
    } finally { setPending(false); }
  }
  async function stop() {
    const request = activeRef.current; if (!request) return;
    setStopping(true);
    try { await api.cancel(request); } catch (e) { report(e); setStopping(false); }
  }
  async function inspect(selectedPath = path) {
    setModelPending(true); setModelError(null); setPreview(null);
    try { setPreview(await api.inspect(selectedPath)); } catch (e) { setModelError(errorMessage(e)); } finally { setModelPending(false); }
  }
  const status = benchmarkBusy ? 'CPU benchmark active' : stopping ? 'Stopping' : active ? (real ? 'CPU loading / streaming' : 'Demo streaming') : pending ? 'Saving' : ready ? (real ? 'Ready to load · CPU baseline' : 'Ready · mock only') : native ? 'Controller unavailable' : 'Browser preview';
  return <div className={`app ${showDiagnostics ? '' : 'diagnostics-hidden'}`}>
    <aside className="sidebar" aria-label="Conversations">
      <div className="wordmark"><Brand/><span>horizon<span className="version"> / 01</span></span></div>
      <button className="new-chat" disabled={!ready || busy} onClick={() => void newChat()}><Icon name="plus"/>New conversation<span className="key-hint">＋</span></button>
      <label className="search"><Icon name="search" size={16}/><input aria-label="Search conversations" placeholder="Search conversations" value={search} onChange={e => setSearch(e.target.value)}/></label>
      <div className="section-label">YOUR WORKSPACE <span>{state.sessions.length.toString().padStart(2,'0')}</span></div>
      <nav className="session-list">{state.sessions.filter(s => `${s.title} ${s.messages.map(m => m.text).join(' ')}`.toLowerCase().includes(search.toLowerCase())).map(s => <button key={s.id} className={`session ${s.id === selected ? 'selected' : ''}`} aria-current={s.id === selected ? 'page' : undefined} disabled={busy} onClick={() => { setSelected(s.id); setFollow(true); }}><Icon name="chat" size={17}/><span>{s.title}</span></button>)}
        {!state.sessions.length && <p className="sidebar-empty">A little room for your<br/>next big idea.</p>}
      </nav>
      <div className="sidebar-bottom"><button className="nav-button" onClick={() => { setDialog('models'); setModelError(null); }} disabled={!ready || busy}><Icon name="box"/>Model library<span>{state.models.length}</span></button><button className="nav-button" onClick={() => { setSettings(state.settings); setDialog('settings'); }} disabled={!ready || busy}><Icon name="sliders"/>Settings</button><div className="local-note"><span className="status-dot"/><div>Local by design<small>No cloud services connected</small></div><Icon name="shield" size={17}/></div></div>
    </aside>
    <main className="main">
      <header className="toolbar"><div className="workspace-title"><Icon name="code"/><span>Coding workspace</span><span className="toolbar-separator">/</span><span className="muted">{session ? 'Conversation' : 'New conversation'}</span></div><div className="toolbar-actions">{session && !session.messages.length && <><button className="icon-button" aria-label="Rename empty conversation" disabled={busy} onClick={() => { setTitle(session.title); setDialog('rename'); }}><Icon name="edit" size={16}/></button><button className="icon-button" aria-label="Delete empty conversation" disabled={busy} onClick={() => setDialog('delete')}><Icon name="trash" size={16}/></button></>}<button className={`icon-button ${showDiagnostics ? 'enabled' : ''}`} aria-label="Toggle diagnostics" aria-pressed={showDiagnostics} onClick={() => setShowDiagnostics(v => !v)}><Icon name="pulse"/></button></div></header>
      <div className="chat-controls"><label className="model-selector"><Icon name="box"/><select aria-label="Select model" value={model} disabled={busy || !ready} onChange={e => setModel(e.target.value)}>{!state.models.length && <option value="mock">Horizon Demo</option>}{state.models.map(m => <option key={m.id} value={m.id}>{m.name}{m.id !== 'mock' && m.id !== 'qwen25-coder-1.5b-cpu' ? ' · unavailable' : ''}</option>)}</select><span className="demo-badge">{model === 'mock' ? 'DEMO' : real ? 'CPU' : 'DISABLED'}</span></label><div className="profiles" aria-label="Generation profile"><button aria-pressed={profile === 'quick'} disabled={busy} onClick={() => setProfile('quick')}>Quick</button><button aria-pressed={profile === 'deep'} disabled={busy} onClick={() => setProfile('deep')}>Deep</button></div></div>
      {real ? <div className="demo-notice"><strong>REAL CPU BASELINE</strong><span>Qwen2.5 Coder 1.5B · 4 threads · 2,048 context · {reliability ? `RELIABILITY TEST BUILD · ${outputLimit}` : outputLimit} output tokens</span></div> : <div className="demo-notice"><span className="tiny-square"/><strong>DEMO / MOCK BACKEND</strong><span>— no language model is running</span></div>}
      {!native && <div className="error-banner" role="status">Layout preview only. Launch the desktop app for saved chats, streaming, and model inspection.</div>}
      {persistence?.unsaved_response && <div className="error-banner" role="alert"><span>Response not saved. It remains in this window; normal close is blocked until saving succeeds.</span><button disabled={pending} onClick={()=>void action(async()=>{await api.retrySave();setPersistence(await api.persistence());})}>Retry save</button></div>}
      {error && <div className="error-banner" role="alert"><span>{error}</span><button className="icon-button" aria-label="Dismiss error" onClick={() => setError(null)}><Icon name="close" size={16}/></button></div>}
      {!allowed && <div className="error-banner" role="status">{selectedModel?.reason} Real inference is disabled. Select Horizon Demo to test chat.</div>}
      <label className="output-limit" hidden={!real}>Real chat output limit <select aria-label="Real chat output limit" value={outputLimit} disabled={busy} onChange={e=>setOutputLimit(Number(e.target.value))}>{[128,256,384,...(reliability?[512]:[])].map(n=><option key={n} value={n}>{n} tokens{n===128?" · baseline":" · explicit longer response"}</option>)}</select><span>Default 128; benchmark baseline stays 128. A larger cap may take longer.</span></label>
      <div className="conversation" key={selected ?? 'empty'} onScroll={e => { const node = e.currentTarget; setFollow(node.scrollHeight - node.scrollTop - node.clientHeight < 100); }}>
        {!session?.messages.length ? <section className="welcome"><div className="welcome-orbit"><Brand large/></div><div className="eyebrow">YOUR IDEAS. YOUR MACHINE.</div><h1>A clear space<br/>to build what’s next.</h1><p>{real ? <>Run a bounded coding request on this device.<br/>Model loading is asynchronous; Stop cancels and unloads.</> : <>Explore the foundation of your local coding assistant.<br/>Start a demo conversation. Keep everything on this device.</>}</p><div className="suggestions">{[{ title: 'Explore the interface', text: 'Show me the demo response', icon: 'chat' }, { title: 'Try a code response', text: 'Show the cancellation interface example', icon: 'code' }, { title: 'Test the stop control', text: 'Stream the demo so I can stop it', icon: 'stop' }].map(item => <button key={item.title} onClick={() => { setInput(item.text); composer.current?.focus(); }} disabled={!ready || busy}><Icon name={item.icon}/><strong>{item.title}</strong><span>{item.text}<span aria-hidden="true"> ↗</span></span></button>)}</div><div className="welcome-footnote">{real ? 'Real model output. No generated code is executed.' : 'A platform preview. The same scripted reply for every prompt.'}</div></section> : <div className="messages"><div className="conversation-heading"><h1>{session.title}</h1><div><button className="icon-button" aria-label="Rename conversation" disabled={busy} onClick={() => { setTitle(session.title); setDialog('rename'); }}><Icon name="edit" size={16}/></button><button className="icon-button" aria-label="Delete conversation" disabled={busy} onClick={() => setDialog('delete')}><Icon name="trash" size={16}/></button></div></div>{session.messages.map(message => <article key={message.id} className={`message ${message.role}`}><div className="message-avatar">{message.role === 'assistant' ? <Brand/> : 'Y'}</div><div className="message-content"><div className="message-meta"><strong>{message.role === 'user' ? 'You' : message.backend === 'llama.cpp_cpu' ? 'Qwen2.5 Coder · CPU' : 'Horizon Demo'}</strong>{message.role === 'assistant' && <span className="demo-badge">{message.backend === 'llama.cpp_cpu' ? 'REAL · CPU' : 'MOCK'}</span>}<time dateTime={new Date(message.created_at).toISOString()}>{new Date(message.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</time></div><MessageBody text={message.text} onError={report}/>{message.role === 'assistant' && <div className="message-status">{message.status === 'streaming' ? <><span className="status-dot pulse"/>{message.backend === 'llama.cpp_cpu' ? 'Loading / generating with llama.cpp…' : 'Streaming scripted demo…'}</> : message.status === 'cancelled' ? 'Stopped · partial response retained' : message.status === 'interrupted' ? 'Interrupted · previous app session ended during this response' : message.status === 'error' ? 'Response failed' : message.backend === 'llama.cpp_cpu' ? completionLabel(message) : 'Demo complete'}<span> · {message.profile === 'deep' ? 'Deep' : 'Quick'} preset</span></div>}</div></article>)}</div>}
        <div ref={end}/>
      </div>
      <div className="composer-area">{!follow && active && <button className="jump-button" onClick={() => setFollow(true)}>Follow response ↓</button>}<form className="composer" onSubmit={e => void send(e)}><textarea ref={composer} aria-label="Message" placeholder="Ask something. Start building." value={input} maxLength={16384} disabled={!ready || busy || !allowed} onChange={e => setInput(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); void send(); } }}/><div className="composer-bottom"><span><Icon name="code" size={15}/>Coding <span className="composer-divider">·</span><span className="composer-local">Local workspace</span></span>{active ? <button type="button" className="stop-button" disabled={stopping} onClick={() => void stop()}><Icon name="stop" size={15}/>{stopping ? 'Stopping…' : 'Stop'}</button> : <button type="submit" className="send-button" aria-label="Send message" disabled={!ready || busy || !input.trim() || !allowed}><Icon name="arrow" size={19}/></button>}</div></form><div className="composer-caption"><span>{real ? 'Real CPU inference. Models load per request and unload on completion or Stop.' : profile === 'deep' ? 'Deep: configuration preset only; demo behavior is unchanged.' : 'Mock responses test the platform. They are not model-generated.'}</span><span>Enter to send <span className="caption-separator">·</span> Shift + Enter for a new line</span></div></div>
      <footer className="statusbar"><span><span className={`status-dot ${active ? 'pulse' : ''}`}/>{status}</span><span>CPU-only inference policy <span className="caption-separator">·</span> V1 foundation</span></footer>
    </main>
    {showDiagnostics && <aside className="diagnostics" aria-label="Diagnostics"><div className="diagnostics-title"><span><Icon name="pulse"/>INSIDE HORIZON</span><button className="icon-button" aria-label="Close diagnostics" onClick={() => setShowDiagnostics(false)}><Icon name="close" size={16}/></button></div><div className="runtime-card"><span className="section-label">BACKEND STATUS</span><div className="runtime-name"><span className="status-dot"/>{real ? 'llama.cpp CPU' : 'Mock adapter'}</div><p>{real ? 'Supervised real inference. Model loads per request.' : <>Deterministic streaming.<br/>No inference worker running.</>}</p><span className="outline-badge">{real ? 'LOCAL · REAL CPU' : 'LOCAL · TEST ONLY'}</span></div><section className="diagnostic-section"><div className="section-label">MEMORY RESEARCH TARGET</div><div className="budget-number">{(state.settings.memory_target_mib / 1024).toFixed(1)}<span>GiB</span></div><div className="budget-rule"/><p>Advisory target, not an enforced cap. Includes the app and future inference processes.</p><dl><div><dt>Controller working set</dt><dd>{bytes(diagnostics?.controller_working_set_bytes)}</dd></div><div><dt>Controller private bytes</dt><dd>{bytes(diagnostics?.controller_private_bytes)}</dd></div><div><dt>Full desktop tree (incl. WebView2)</dt><dd>Unavailable</dd></div><div><dt>System available</dt><dd>{bytes(diagnostics?.system_available_bytes)}</dd></div></dl><p className="fine-print">Controller measurements exclude WebView2 and file cache. These are separate memory measures.</p></section><section className="diagnostic-section" aria-label="Local storage status"><div className="section-label">LOCAL STORAGE</div><p>{persistence?.unsaved_response?"Unsaved response — retry required":persistence?.last_error?"Save error — see details":"No unsaved response reported"}</p><details><summary>Storage location and save status</summary><p className="storage-path">{persistence?.state_path ?? "Unavailable"}</p><p>Saved chats: {persistence?.session_count ?? "Unknown"} · file {bytes(persistence?.state_bytes)}</p><p>Pending recovery file: {persistence?.pending_save_exists?"Present — preserved; review before saving":"None reported"}</p><p>File modified: {persistence?.state_modified_unix_ms?new Date(persistence.state_modified_unix_ms).toLocaleString():"Unknown"}</p><p>Last save in this process: {persistence?.last_save_unix_ms?new Date(persistence.last_save_unix_ms).toLocaleString():"No save yet"}</p>{persistence?.last_error && <p role="alert">{persistence.last_error}</p>}<p>Chat creation, prompt and final/Stop saves are automatic. Streaming chunks are not saved individually. Active-chat and backend selection are stored separately in this UI origin.</p></details></section><section className="diagnostic-section"><div className="section-label">MACHINE & TELEMETRY</div><dl><div><dt>Platform</dt><dd>{diagnostics?.platform ?? 'Unavailable'}</dd></div><div><dt>Logical CPUs</dt><dd>{diagnostics?.logical_cpus ?? 'Unavailable'}</dd></div><div><dt>CPU utilization</dt><dd>Unavailable</dd></div><div><dt>Temperature</dt><dd>Unavailable</dd></div><div><dt>Horizon-attributed SSD I/O</dt><dd>Unavailable</dd></div><div><dt>Inference speed / first output</dt><dd>{real ? 'See CPU profiling below' : 'Not measured'}</dd></div></dl></section><InferencePanel enabled={ready && real} reliability={reliability}/><FixturePanel enabled={ready && model === 'mock'}/><div className="safety-note"><Icon name="shield"/><div><strong>A deliberate starting point</strong><p>CPU baseline loads only by explicit request. Model files remain read-only; the 4 GiB target is not enforced.</p></div></div></aside>}
    {dialog === 'rename' && session && <Modal error={error} title="Rename conversation" onClose={() => setDialog(null)}><form onSubmit={e => { e.preventDefault(); void action(async () => { await api.rename(session.id,title); await refresh(); setDialog(null); }); }}><label className="field">Conversation name<input autoFocus value={title} maxLength={120} onChange={e => setTitle(e.target.value)}/></label><div className="dialog-actions"><button type="button" onClick={() => setDialog(null)}>Cancel</button><button className="primary" disabled={pending || !title.trim()}>Save name</button></div></form></Modal>}
    {dialog === 'delete' && session && <Modal error={error} title="Delete conversation?" onClose={() => setDialog(null)}><p>“{session.title}” and its messages will be removed from local storage. This cannot be undone.</p><div className="dialog-actions"><button onClick={() => setDialog(null)}>Keep conversation</button><button className="danger" disabled={pending} onClick={() => void action(async () => { await api.delete(session.id); const next = await refresh(); setSelected(next.sessions[0]?.id ?? null); setDialog(null); })}>Delete conversation</button></div></Modal>}
    {dialog === 'settings' && <Modal error={error} title="Workspace settings" onClose={() => setDialog(null)}><p>Saved preferences for future configurable backends. The approved CPU baseline uses its fixed limits shown in chat; these values do not enforce a physical memory cap or change the scripted demo.</p><form onSubmit={e => { e.preventDefault(); void action(async () => { await api.settings(settings); await refresh(); setDialog(null); }); }}><div className="settings-grid"><label className="field">Memory target (MiB)<input type="number" min={512} max={4096} required value={settings.memory_target_mib} onChange={e => setSettings({ ...settings, memory_target_mib: Number(e.target.value) })}/></label><label className="field">CPU threads (future worker)<input type="number" min={1} max={4} required value={settings.cpu_threads} onChange={e => setSettings({ ...settings, cpu_threads: Number(e.target.value) })}/></label><label className="field">Context token target<select value={settings.context_tokens} onChange={e => setSettings({ ...settings, context_tokens: Number(e.target.value) })}><option value={2048}>2,048 tokens</option><option value={4096}>4,096 tokens</option></select></label><label className="field">Output token bound<input type="number" min={32} max={512} required value={settings.max_output_tokens} onChange={e => setSettings({ ...settings, max_output_tokens: Number(e.target.value) })}/></label><label className="field">Appearance<select value={settings.theme} onChange={e => setSettings({ ...settings, theme: e.target.value as Settings['theme'] })}><option value="system">Follow system</option><option value="dark">Dark</option><option value="light">Light</option></select></label></div><div className="info-box">Quick and Deep are saved profile labels in V1. Context limits, token limits, and CPU thread settings are reserved for a verified inference adapter.</div><div className="dialog-actions"><button type="button" onClick={() => setDialog(null)}>Cancel</button><button className="primary" disabled={pending}>Save settings</button></div></form></Modal>}
    {dialog === 'models' && <Modal error={error} title="Local model library" onClose={() => setDialog(null)}><p>Register an existing GGUF file. Inspection reads only its 24-byte header; it does not copy or load weights.</p><button className="primary" disabled={pending || modelPending} onClick={() => void action(async () => { await api.registerCpu(); await refresh(); setModel('qwen25-coder-1.5b-cpu'); setDialog(null); })}>Verify and register approved Qwen CPU baseline</button><div className="model-list">{state.models.map(m => <div className="model-record" key={m.id}><Icon name="box"/><div><strong>{m.name}</strong><small>{m.compatibility} · {m.id === 'mock' ? 'Built-in demo' : bytes(m.bytes)}</small><p>{m.id==='qwen25-coder-1.5b-cpu'?'Approved CPU baseline. Chat defaults to 128 tokens; explicit 256/384 choices. Benchmark baseline remains 128.':m.reason}</p>{m.path && <code>{m.path}</code>}</div>{m.id !== 'mock' && <button className="icon-button" aria-label={`Remove ${m.name} from registry`} disabled={pending || modelPending} onClick={() => void action(async () => { await api.remove(m.id); if (model === m.id) setModel('mock'); await refresh(); })}><Icon name="close" size={16}/></button>}</div>)}</div><label className="field">Absolute local .gguf path<input value={path} disabled={modelPending} placeholder="C:\Models\example.gguf" onChange={e => { setPath(e.target.value); setPreview(null); setModelError(null); }}/></label><div className="import-actions"><button disabled={modelPending} onClick={() => { void open({ multiple: false, directory: false, filters: [{ name: 'GGUF model', extensions: ['gguf'] }] }).then(result => { if (typeof result === 'string') { setPath(result); void inspect(result); } }).catch(e => setModelError(errorMessage(e))); }}>Browse local files</button><button disabled={!path.trim() || modelPending} onClick={() => void inspect()}>{modelPending ? 'Inspecting…' : 'Inspect header'}</button></div>{modelError && <div className="error-banner" role="alert">{modelError}</div>}{preview && <div className="info-box"><strong>{preview.compatibility} · {preview.name}</strong><p>{preview.reason}</p><dl><div><dt>File size</dt><dd>{bytes(preview.bytes)}</dd></div><div><dt>GGUF version</dt><dd>{preview.version ?? 'Unknown'}</dd></div><div><dt>Architecture / quantization</dt><dd>Unknown</dd></div><div><dt>License / checksum / tokenizer</dt><dd>Unknown</dd></div></dl><button className="primary" disabled={preview.compatibility === 'Incompatible' || modelPending || pending} onClick={() => void action(async () => { await api.register(path); await refresh(); setPreview(null); setPath(''); })}>Register without loading</button></div>}<p className="fine-print">Only the approved pinned Qwen CPU baseline can run. Registering other files does not establish compatibility, verify its contents, or grant permission to load it. Removing an entry leaves the file untouched.</p></Modal>}
  </div>;
}
