// Tauri adapter for the workbench restoration document. The native command
// owns the config path and atomic file replacement; this module only bridges
// the JSON document to the consumer-owned SnapshotPort.

import { invoke } from '@tauri-apps/api/core';
import { createJsonSnapshotPort, type SnapshotPort } from '../../workbench/app';

export function createDesktopSnapshotPort(): SnapshotPort {
	return createJsonSnapshotPort({
		load: () => invoke<string | null>('workbench_snapshot_load'),
		save: (document) => invoke<void>('workbench_snapshot_save', { document })
	});
}
