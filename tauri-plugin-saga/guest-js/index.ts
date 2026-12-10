import { invoke } from '@tauri-apps/api/core';

export async function isNdefAvailable(): Promise<boolean> {
  return await invoke<{ available: boolean }>(
    'plugin:saga|is_ndef_available',
  ).then((r) => r.available);
}

export async function getNdefPayloads(): Promise<number[][]> {
  return await invoke<{ payloads: number[][] }>(
    'plugin:saga|get_ndef_payloads',
  ).then((r) => r.payloads);
}
