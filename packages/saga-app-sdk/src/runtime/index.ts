import type { SagaBridgeVersion } from '../types';
import { createBridgeRuntimeCore } from '../bridge/core';
import type { SagaClient } from '../types';
import { createSagaClient } from './create-client';
import { debugComms } from '../debug';
import { dispatchRuntimeEvent, isRuntimeEventEnvelope } from './events';

export const SAGA_BRIDGE_VERSION: SagaBridgeVersion = 'v1';

type SagaWindow = Window &
  typeof globalThis & {
    __SAGA__?: SagaClient;
    __SAGA_RUNTIME_BRIDGE_INITIALIZED__?: boolean;
  };

function getSagaWindow(): SagaWindow {
  return window as SagaWindow;
}

export function initSagaRuntimeBridge(): boolean {
  const w = getSagaWindow();

  if (w.__SAGA__) {
    return true;
  }

  if (w.__SAGA_RUNTIME_BRIDGE_INITIALIZED__) {
    return true;
  }

  const core = createBridgeRuntimeCore({
    version: SAGA_BRIDGE_VERSION,
    invokeCommand: 'apps_invoke_bridge',
    subscribeCommand: 'apps_subscribe_bridge',
    requestIdPrefix: 'saga',
    onEvent(data) {
      debugComms('user:event:raw', data);

      if (!isRuntimeEventEnvelope(data)) {
        console.warn('[Saga SDK] Dropped malformed runtime event:', data);
        return;
      }

      dispatchRuntimeEvent(data);
    },
  });

  if (!core) {
    return false;
  }

  w.__SAGA_RUNTIME_BRIDGE_INITIALIZED__ = true;

  w.__SAGA__ = createSagaClient(core);

  return true;
}
