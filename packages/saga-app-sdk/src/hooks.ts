import { getSagaClient, hasSagaBridge } from './client';
import type { SagaClient } from './types';

let promise: Promise<SagaClient> | null = null;

export function useSagaClient(): SagaClient {
  if (typeof window !== 'undefined' && window.__SAGA__) {
    return window.__SAGA__;
  }

  if (!hasSagaBridge()) {
    throw new Error('Saga bridge is not available');
  }

  promise ??= getSagaClient();

  throw promise;
}
