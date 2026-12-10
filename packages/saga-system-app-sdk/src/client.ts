import type { SagaSystemClient } from './types';
import {
  getSagaSystemClient as getRuntimeSagaSystemClient,
  initSagaSystemRuntimeBridge,
} from './runtime';

type SagaSystemGlobal = typeof globalThis & {
  __TAURI__?: unknown;
  __SAGA_SYSTEM__?: SagaSystemClient;
};

export function isSagaSystemRuntimeAvailable(): boolean {
  return !!(globalThis as SagaSystemGlobal).__TAURI__;
}

function getClientFromWindow(): SagaSystemClient | undefined {
  if (typeof window === 'undefined') {
    return undefined;
  }

  return (window as SagaSystemGlobal).__SAGA_SYSTEM__;
}

export function isSagaSystemBridgeInitialized(): boolean {
  return !!getClientFromWindow();
}

export function hasSagaSystemBridge(): boolean {
  return !!getClientFromWindow();
}

export async function getSagaSystemClient(): Promise<SagaSystemClient> {
  return await getRuntimeSagaSystemClient();
}

function isObject(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === 'object';
}

export function formatSagaError(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === 'string') return err;

  if (isObject(err)) {
    if (typeof err.message === 'string') return err.message;
    if (typeof err.reason === 'string') return err.reason;

    try {
      return JSON.stringify(err, null, 2);
    } catch {
      return 'Unknown Saga error';
    }
  }

  return String(err);
}

export { initSagaSystemRuntimeBridge };
