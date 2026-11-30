import { useEffect, useRef, useState, type ReactNode } from 'react';
export function Icon({ name, size = 18 }: { name: string; size?: number }) {
  const paths: Record<string, ReactNode> = {
    plus: <path d="M12 5v14M5 12h14"/>, chat: <path d="M5 4h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-5 3V6a2 2 0 0 1 1-2Z"/>,
    sliders: <><path d="M4 7h16M4 17h16M8 4v6M16 14v6"/></>, arrow: <path d="m5 12 7-7 7 7M12 5v15"/>,
    stop: <rect x="6" y="6" width="12" height="12" rx="2"/>, box: <><path d="m12 3 9 5v8l-9 5-9-5V8l9-5ZM3 8l9 5 9-5M12 13v8"/></>,
    chevron: <path d="m8 10 4 4 4-4"/>, code: <path d="m8 7-5 5 5 5m8-10 5 5-5 5m-3-13-2 16"/>,
    copy: <><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V4H4v12h4"/></>,
    search: <><circle cx="10" cy="10" r="6"/><path d="m15 15 5 5"/></>, close: <path d="m6 6 12 12M6 18 18 6"/>,
    trash: <path d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7"/>, edit: <path d="m4 16 12-12 4 4L8 20H4v-4ZM13 7l4 4"/>,
    pulse: <path d="M2 12h5l3-7 4 14 3-7h5"/>, shield: <path d="m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6l8-3Zm-4 9 3 3 5-6"/>,
  };
  return <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{paths[name] ?? paths.code}</svg>;
}
export function Brand({ large = false }: { large?: boolean }) { return <span className={`brand-mark ${large ? 'large' : ''}`} aria-hidden="true"><span/><span/><span/></span>; }
export function Modal({ title, children, onClose, error }: { title: string; children: ReactNode; onClose: () => void; error?: string | null }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => { const dialog = ref.current; const previous = document.activeElement as HTMLElement; dialog?.showModal(); return () => { dialog?.close(); previous?.focus(); }; }, []);
  return <dialog ref={ref} className="modal" aria-label={title} onCancel={e => { e.preventDefault(); onClose(); }}><div className="modal-heading"><h2>{title}</h2><button className="icon-button" onClick={onClose} aria-label="Close dialog"><Icon name="close"/></button></div>{error && <div className="error-banner" role="alert">{error}</div>}{children}</dialog>;
}
function highlight(code: string) {
  return code.split(/(\/\/[^\n]*|"[^"\n]*"|'[^'\n]*'|\b(?:const|let|type|interface|return|function|async|await|export|import|string|number|boolean|from)\b)/g).map((part, i) => <span key={i} className={part.startsWith('//') ? 'syntax-comment' : /^['"]/.test(part) ? 'syntax-string' : /^(const|let|type|interface|return|function|async|await|export|import|string|number|boolean|from)$/.test(part) ? 'syntax-keyword' : undefined}>{part}</span>);
}
export function MessageBody({ text, onError }: { text: string; onError: (error: unknown) => void }) {
  const [copied, setCopied] = useState<number | null>(null);
  const parts = text.split(/```/);
  return <div className="message-body">{parts.map((part, i) => {
    if (i % 2 === 0) return <div className="prose" key={i}>{part}</div>;
    const newline = part.indexOf('\n'); const language = newline < 0 ? 'code' : part.slice(0,newline).trim(); const code = newline < 0 ? part : part.slice(newline + 1);
    return <div className="code-block" key={i}><div className="code-heading"><span>{language || 'code'}</span><button onClick={() => { navigator.clipboard.writeText(code).then(() => setCopied(i)).catch(onError); }}><Icon name="copy" size={14}/>{copied === i ? 'Copied' : 'Copy code'}</button></div><pre><code>{highlight(code)}</code></pre></div>;
  })}</div>;
}
export function bytes(value: number | null | undefined) { if (value == null) return 'Unavailable'; return value >= 1073741824 ? `${(value / 1073741824).toFixed(2)} GiB` : `${(value / 1048576).toFixed(1)} MiB`; }
