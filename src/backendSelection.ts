export const backendSelectionKey = 'horizon.selectedBackend.v1';
export function restoredBackend(saved: string | null, registered: string[]): string {
  return saved === 'qwen25-coder-1.5b-cpu' && registered.includes(saved) ? saved : 'mock';
}
