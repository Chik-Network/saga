import { initSagaRuntimeBridge } from './runtime';
import type { SagaClient } from './types';
import { bootstrapTheme } from './theme/bootstrap';
import { formatSagaError } from './client/errors';

type SagaGlobal = typeof globalThis & {
  __TAURI__?: unknown;
};

export { formatSagaError };

export function isSagaRuntimeAvailable(): boolean {
  return !!(globalThis as SagaGlobal).__TAURI__;
}

function getClientFromWindow(): SagaClient | undefined {
  if (typeof window === 'undefined') {
    return undefined;
  }

  return window.__SAGA__;
}

export function isSagaBridgeInitialized(): boolean {
  return !!getClientFromWindow();
}

export function hasSagaBridge(): boolean {
  return !!getClientFromWindow();
}

export async function getSagaClient(): Promise<SagaClient> {
  let client = getClientFromWindow();

  if (!client) {
    initSagaRuntimeBridge();
    client = getClientFromWindow();
  }

  if (!client) {
    throw new Error('Saga bridge is unavailable in this runtime.');
  }

  bootstrapTheme(client);

  return client;
}
