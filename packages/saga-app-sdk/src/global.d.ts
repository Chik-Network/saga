import type { SagaAppInfo, SagaClient } from './types';

declare global {
  interface Window {
    __SAGA__?: SagaClient;
    __SAGA_APP_INFO__?: SagaAppInfo;
    __SAGA_RUNTIME_BRIDGE_INITIALIZED__?: boolean;
  }
}

export {};
