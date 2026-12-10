import type { SagaBridgeVersion } from '../types';
import { createBridgeRuntimeCore, parseJsonOrNull } from '../bridge/core';
import type { SagaClient } from '../types';
import { createSagaClient } from './create-client';
import { debugComms } from '../debug';
import { dispatchRuntimeEvent, isRuntimeEventEnvelope } from './events';

export const SAGA_BRIDGE_VERSION: SagaBridgeVersion = 'v1';

type SagaListenEvent<T = unknown> = {
  payload: T;
};

type SagaUnlisten = () => void;

type SagaWebviewHandle = {
  label: string;
  listen<T = unknown>(
    event: string,
    handler: (event: SagaListenEvent<T>) => void,
  ): Promise<SagaUnlisten>;
};

type SagaWindow = Window &
  typeof globalThis & {
    __SAGA__?: SagaClient;
    __SAGA_RUNTIME_BRIDGE_INITIALIZED__?: boolean;
  };

type RustLikeBridgeSuccessResponse = {
  bridgeVersion: SagaBridgeVersion;
  id: string;
  ok: true;
  result?: unknown;
  resultJson?: string;
};

type RustLikeBridgeErrorResponse = {
  bridgeVersion: SagaBridgeVersion;
  id: string;
  ok: false;
  error: {
    code: string;
    message: string;
  };
};

type RustLikeBridgeResponse =
  RustLikeBridgeSuccessResponse | RustLikeBridgeErrorResponse;

function getSagaWindow(): SagaWindow {
  return window as SagaWindow;
}

function bridgeResponseResult(data: RustLikeBridgeSuccessResponse): unknown {
  if ('result' in data) {
    return data.result;
  }

  return parseJsonOrNull(data.resultJson);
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
    requestIdPrefix: 'saga',
  });

  if (!core) {
    return false;
  }

  const webview = core.webview as SagaWebviewHandle;

  w.__SAGA_RUNTIME_BRIDGE_INITIALIZED__ = true;

  webview
    .listen('saga-bridge:event', (event: SagaListenEvent) => {
      const data = event.payload;
      debugComms('user:event:raw', data);

      if (!isRuntimeEventEnvelope(data)) {
        console.warn('[Saga SDK] Dropped malformed runtime event:', data);
        return;
      }

      try {
        dispatchRuntimeEvent(data);
      } catch (error: unknown) {
        console.error('Failed to dispatch Saga bridge runtime event:', error);
      }
    })
    .catch((error: unknown) => {
      console.error('Failed to subscribe to saga-bridge:event:', error);
    });

  webview
    .listen<RustLikeBridgeResponse>(
      'saga-bridge:response',
      (event: SagaListenEvent<RustLikeBridgeResponse>) => {
        const data = event.payload;
        debugComms('user:response:raw', data);

        if (!data || data.bridgeVersion !== SAGA_BRIDGE_VERSION) {
          console.warn('[Saga SDK] Dropped malformed bridge response:', data);
          return;
        }

        const pending = core.pendingRequests.get(data.id);
        if (!pending) {
          console.warn(
            '[Saga SDK] Response for unknown request id:',
            data.id,
            data,
          );
          return;
        }

        core.pendingRequests.delete(data.id);
        window.clearTimeout(pending.timeoutId);

        if (data.ok) {
          pending.resolve(bridgeResponseResult(data));
        } else {
          pending.reject(
            new Error(data.error?.message || 'Unknown Saga bridge error'),
          );
        }
      },
    )
    .catch((error: unknown) => {
      console.error('Failed to subscribe to saga-bridge:response:', error);
    });

  w.__SAGA__ = createSagaClient(core);

  return true;
}
