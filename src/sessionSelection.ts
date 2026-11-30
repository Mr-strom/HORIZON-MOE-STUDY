export const sessionSelectionKey = 'horizon.selectedSession.v1';
export function restoredSession(saved:string|null,sessionIds:string[]):string|null {
  return saved && sessionIds.includes(saved) ? saved : sessionIds[0] ?? null;
}
