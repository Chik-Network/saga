import { invoke } from '@tauri-apps/api/core';

async function isNdefAvailable() {
    return await invoke('plugin:saga|is_ndef_available').then((r) => r.available);
}
async function getNdefPayloads() {
    return await invoke('plugin:saga|get_ndef_payloads').then((r) => r.payloads);
}

export { getNdefPayloads, isNdefAvailable };
