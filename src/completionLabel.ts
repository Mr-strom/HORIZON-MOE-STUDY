import type { Message } from './types';
export function completionLabel(message: Pick<Message,'status'|'completion'>): string {
  if(message.status==='cancelled') return 'Stopped · partial response saved';
  if(message.status==='interrupted') return 'Interrupted · previous app session ended during this response';
  if(message.status==='error') return 'Response failed · partial output may be incomplete';
  const c=message.completion;
  if(c?.finish_reason==='length') return `Incomplete · output limit reached (${c.output_limit} tokens). No automatic continuation.`;
  if(c?.finish_reason==='stop') return 'Server stopped · end-of-generation or stop sequence; code correctness not verified';
  if(c?.finish_reason) return `Stream ended · server finish reason: ${c.finish_reason}; completeness not verified`;
  return 'Stream ended · completion reason unavailable; completeness not verified';
}
