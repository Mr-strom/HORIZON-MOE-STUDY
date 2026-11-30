import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Diagnostics, ModelRecord, Settings, Snapshot, StreamEvent } from './types';
export const native = isTauri();
function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  if (!native) return Promise.reject(new Error('Open the Horizon desktop app. The browser preview has no controller or persistence.'));
  return invoke<T>(name, args);
}
export interface PersistenceStatus {state_path:string|null;state_bytes:number|null;state_modified_unix_ms:number|null;pending_save_exists:boolean;unsaved_response:boolean;last_error:string|null;last_save_unix_ms:number|null;session_count:number}
export const api = {
  persistence:()=>command<PersistenceStatus>('persistence_status'),
  retrySave:()=>command<void>('retry_save'),
  benchmarkStatus: () => command<{active:boolean}>('benchmark_status'),
  profiling: (enabled:boolean) => command<void>('set_profiling',{enabled}),
  acknowledge: (requestId: string, revision: number) => command<void>('acknowledge_stream', { requestId, revision }),
  reliabilityMode: () => command<boolean>('reliability_mode'),
  registerCpu: () => command<void>('register_cpu_baseline'),
  snapshot: () => command<Snapshot>('snapshot'),
  create: () => command<string>('create_session'),
  rename: (sessionId: string, title: string) => command<void>('rename_session', { sessionId, title }),
  delete: (sessionId: string) => command<void>('delete_session', { sessionId }),
  settings: (settings: Settings) => command<void>('save_settings', { settings }),
  inspect: (path: string) => command<ModelRecord>('inspect_model', { path }),
  register: (path: string) => command<void>('register_model', { path }),
  remove: (modelId: string) => command<void>('remove_model', { modelId }),
  diagnostics: () => command<Diagnostics>('get_diagnostics'),
  prepare: (sessionId: string, prompt: string, profile: string, modelId: string, maxOutputTokens=128) => command<{ request_id: string; snapshot: Snapshot }>(modelId === 'mock' ? 'prepare_generation' : 'prepare_real_generation', { sessionId, prompt, profile, modelId, ...(modelId!=='mock'?{maxOutputTokens}:{}) }),
  run: (requestId: string, real = false) => command<void>(real ? 'run_real_generation' : 'run_generation', { requestId }),
  cancel: (requestId: string) => command<void>('cancel_generation', { requestId }),
  onStream: (handler: (event: StreamEvent) => void) => listen<StreamEvent>('horizon-stream', event => handler(event.payload)),
  onError: (handler: (error: unknown) => void) => listen('horizon-error', event => handler(event.payload)),
};
export function errorMessage(error: unknown): string {
  if (error && typeof error === 'object' && 'message' in error) return String(error.message);
  return String(error);
}
