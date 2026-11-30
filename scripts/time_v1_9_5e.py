"""Bounded development timing and read-only owned-child diagnostics. No networking."""
import argparse
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/v1_9_5e'
JOURNAL = OUT / 'timings.jsonl'


class Memory(ctypes.Structure):
    _fields_ = [('cb', wintypes.DWORD), ('faults', wintypes.DWORD)] + [
        (n, ctypes.c_size_t) for n in ('peak_ws', 'ws', 'peak_paged', 'paged',
                                     'peak_nonpaged', 'nonpaged', 'commit', 'peak_commit', 'private')]


def sample(proc):
    """Samples one owned process, excluding descendants; CPU is cumulative seconds."""
    m = Memory(); m.cb = ctypes.sizeof(m)
    k = ctypes.WinDLL('kernel32', use_last_error=True)
    p = ctypes.WinDLL('psapi', use_last_error=True)
    p.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]
    k.GetProcessTimes.argtypes = [wintypes.HANDLE] + [ctypes.c_void_p] * 4
    ft = [ctypes.c_ulonglong() for _ in range(4)]
    mem_ok = p.GetProcessMemoryInfo(int(proc._handle), ctypes.byref(m), m.cb)
    cpu_ok = k.GetProcessTimes(int(proc._handle), *[ctypes.byref(x) for x in ft])
    return {'working_set': m.ws if mem_ok else None,
            'peak_working_set': m.peak_ws if mem_ok else None,
            'private_bytes': m.private if mem_ok else None,
            'cpu_seconds': (ft[2].value + ft[3].value) / 1e7 if cpu_ok else None}


def record(row):
    OUT.mkdir(parents=True, exist_ok=True)
    if JOURNAL.exists() and (JOURNAL.stat().st_size > 262144 or len(JOURNAL.read_text().splitlines()) >= 256):
        raise RuntimeError('Timing history bound')
    with JOURNAL.open('a', encoding='utf-8') as f:
        f.write(json.dumps(row) + '\n'); f.flush(); os.fsync(f.fileno())


def run(phase, args, timeout=300):
    if not args or not phase.replace('-', '').replace('_', '').isalnum():
        raise ValueError('Phase and developer command required')
    OUT.mkdir(parents=True, exist_ok=True)
    log = OUT / (phase + '.log')
    if log.exists():
        raise RuntimeError('Preserve earlier timing/log: choose a new phase name')
    start = time.perf_counter(); samples = []; peak_cpu = None; previous = None
    with log.open('wb') as f:
        p = subprocess.Popen(args, cwd=ROOT, stdout=f, stderr=subprocess.STDOUT,
                             creationflags=0x08000000)
        try:
            while True:
                now = time.perf_counter(); s = sample(p); samples.append(s)
                if previous and s['cpu_seconds'] is not None and previous[1] is not None:
                    pct = 100 * max(0, s['cpu_seconds'] - previous[1]) / max(1e-9, now - previous[0])
                    peak_cpu = max(peak_cpu or 0, pct)
                previous = now, s['cpu_seconds']
                if p.poll() is not None: break
                if now - start > timeout or log.stat().st_size > 16 * 1048576:
                    p.kill(); p.wait(); raise RuntimeError('Owned development child timeout/output bound')
                time.sleep(.25)
        finally:
            if p.poll() is None: p.kill(); p.wait()
            def maximum(key):
                values = [s[key] for s in samples if s[key] is not None]
                return max(values) if values else None
            row = {'phase': phase, 'command': args, 'seconds': time.perf_counter() - start,
                   'exit_code': p.returncode, 'sample_count': len(samples),
                   'cpu_seconds': maximum('cpu_seconds'),
                   'peak_cpu_one_core_percent_sampled': peak_cpu,
                   'peak_working_set': maximum('peak_working_set'),
                   'private_bytes_max_sampled': maximum('private_bytes'),
                   'scope': 'owned immediate process only; compiler/cargo descendants excluded',
                   'clock': 'perf_counter monotonic; inclusive wall time; 250ms sampling'}
            record(row)
    print(json.dumps(row, indent=2))
    if p.returncode: raise SystemExit(p.returncode)


if __name__ == '__main__':
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('phase'); ap.add_argument('--timeout', type=int, default=300)
    ap.add_argument('command', nargs=argparse.REMAINDER)
    a = ap.parse_args(); run(a.phase, a.command, a.timeout)
