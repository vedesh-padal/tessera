/**
 * Sidebar tree views that are intentionally stubs until their feature lands
 * (`01 §3.1`). `tessera.map` moved to an editor panel in TASK-039.
 */
export interface StubView {
  id: string;
  message: string;
}

export const STUB_VIEWS: readonly StubView[] = [
  { id: "tessera.scopes", message: "Scopes arrive with TASK-015" },
  { id: "tessera.overlays", message: "Overlays arrive with the AI overlay work" },
  { id: "tessera.index", message: "Index arrives with TASK-031" },
];
