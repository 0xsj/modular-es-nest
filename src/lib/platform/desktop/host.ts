// Detects whether the frontend runs inside the Tauri host. Root uses this to
// choose native adapters over preview adapters; nothing below root reads it.

export type HostKind = 'tauri' | 'browser';

export function detectHost(): HostKind {
	return typeof globalThis === 'object' && '__TAURI_INTERNALS__' in globalThis ? 'tauri' : 'browser';
}
