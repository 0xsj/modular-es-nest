// Tauri adapter for the Preferences transport port. The only frontend module
// that imports the Tauri SDK for this capability. Commands take one document
// string and resolve with the outcome envelope as plain data; a rejected
// promise is left to the service, which maps it per the wire contract.

import { invoke } from '@tauri-apps/api/core';
import type { PreferencesOperation } from '../../services/preferences/model';
import type { PreferencesTransport } from '../../services/preferences/preferences';

const COMMANDS: Readonly<Record<PreferencesOperation, string>> = {
	read: 'preferences_read',
	list: 'preferences_list',
	replace: 'preferences_replace',
	remove: 'preferences_remove',
	resolve: 'preferences_resolve'
};

export function createDesktopPreferencesTransport(): PreferencesTransport {
	return {
		call(operation, document) {
			return invoke<unknown>(COMMANDS[operation], { document });
		}
	};
}
