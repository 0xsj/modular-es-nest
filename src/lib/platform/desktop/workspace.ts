// Tauri adapter for the Workspace transport port. Native command names stay
// at this platform boundary; services and components only see raw envelopes.

import { invoke } from '@tauri-apps/api/core';
import type { WorkspaceOperation } from '../../services/workspace/model';
import type { WorkspaceTransport } from '../../services/workspace/workspace';

const COMMANDS: Readonly<Record<WorkspaceOperation, string>> = {
	read: 'workspace_read',
	list: 'workspace_list',
	register: 'workspace_register',
	rename: 'workspace_rename',
	archive: 'workspace_archive',
	restore: 'workspace_restore',
	forget: 'workspace_forget'
};

export function createDesktopWorkspaceTransport(): WorkspaceTransport {
	return {
		call(operation, document) {
			return invoke<unknown>(COMMANDS[operation], { document });
		}
	};
}
