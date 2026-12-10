import type { SagaSystemClient } from './types';

declare global {
  interface Window {
    __SAGA_SYSTEM__?: SagaSystemClient;
    __SAGA_SYSTEM_RUNTIME_BRIDGE_INITIALIZED__?: boolean;
  }
}

export {};
