import type * as Generated from './generated-types';
import type { SagaSystemBridgeVersion, SagaSystemClient } from './types';
import {
  createBridgeRuntimeCore,
  debugComms,
  getSagaClient,
  parseJsonOrNull,
} from 'saga-app-sdk';

export const SAGA_SYSTEM_BRIDGE_VERSION: SagaSystemBridgeVersion = 'v1';

type SagaSystemListenEvent<T = unknown> = {
  payload: T;
};

type SagaUnlisten = () => void;

type SagaWebviewHandle = {
  label: string;
  listen<T = unknown>(
    event: string,
    handler: (event: SagaSystemListenEvent<T>) => void,
  ): Promise<SagaUnlisten>;
};

type SagaSystemWindow = Window &
  typeof globalThis & {
    __SAGA_SYSTEM__?: SagaSystemClient;
  };

type SystemRuntimeEventEnvelope<T = unknown> = {
  type: string;
  payload: T;
};

type RustLikeSystemBridgeSuccessResponse = {
  bridgeVersion: SagaSystemBridgeVersion;
  id: string;
  ok: true;
  result?: unknown;
  resultJson?: string;
};

type RustLikeSystemBridgeErrorResponse = {
  bridgeVersion: SagaSystemBridgeVersion;
  id: string;
  ok: false;
  error: {
    code: string;
    message: string;
  };
};

type RustLikeSystemBridgeResponse =
  RustLikeSystemBridgeSuccessResponse | RustLikeSystemBridgeErrorResponse;

function getSagaWindow(): SagaSystemWindow {
  return window as SagaSystemWindow;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === 'object';
}

function mergeClients<T>(path: string, base: unknown, extension: unknown): T {
  if (!isObject(base) || !isObject(extension)) {
    throw new Error(
      `Cannot merge non-object client namespace: ${path || 'root'}`,
    );
  }

  const result: Record<string, unknown> = { ...base };

  for (const [key, extensionValue] of Object.entries(extension)) {
    const nextPath = path ? `${path}.${key}` : key;
    const baseValue = result[key];

    if (baseValue === undefined) {
      result[key] = extensionValue;
      continue;
    }

    const bothObjects = isObject(baseValue) && isObject(extensionValue);
    const eitherFunction =
      typeof baseValue === 'function' || typeof extensionValue === 'function';

    if (bothObjects && !eitherFunction) {
      result[key] = mergeClients(nextPath, baseValue, extensionValue);
      continue;
    }

    throw new Error(`Duplicate Saga client method: ${nextPath}`);
  }

  return result as T;
}

function isSystemRuntimeEventEnvelope(
  value: unknown,
): value is SystemRuntimeEventEnvelope {
  return (
    isObject(value) && typeof value.type === 'string' && 'payload' in value
  );
}

function dispatchSystemRuntimeEvent(data: SystemRuntimeEventEnvelope) {
  window.dispatchEvent(
    new CustomEvent<SystemRuntimeEventEnvelope>('saga-system:event', {
      detail: data,
    }),
  );

  window.dispatchEvent(
    new CustomEvent<SystemRuntimeEventEnvelope>(
      `saga-system:event:${data.type}`,
      { detail: data },
    ),
  );
}

function onSystemRuntimeEventType<T>(
  type: string,
  handler: (event: T) => void,
): () => void {
  const listener = (event: Event) => {
    const custom = event as CustomEvent<SystemRuntimeEventEnvelope<T>>;
    handler(custom.detail.payload);
  };

  window.addEventListener(
    `saga-system:event:${type}`,
    listener as EventListener,
  );

  return () => {
    window.removeEventListener(
      `saga-system:event:${type}`,
      listener as EventListener,
    );
  };
}

function bridgeResponseResult(
  data: RustLikeSystemBridgeSuccessResponse,
): unknown {
  if ('result' in data) {
    return data.result;
  }

  return parseJsonOrNull(data.resultJson);
}

export function initSagaSystemRuntimeBridge(): boolean {
  const w = getSagaWindow();

  if (w.__SAGA_SYSTEM__) {
    return true;
  }

  const core = createBridgeRuntimeCore({
    version: SAGA_SYSTEM_BRIDGE_VERSION,
    invokeCommand: 'apps_invoke_system_bridge',
    requestIdPrefix: 'saga-system',
  });

  if (!core) {
    return false;
  }

  const webview = core.webview as SagaWebviewHandle;
  const callHost = core.callHost;

  webview
    .listen<RustLikeSystemBridgeResponse>(
      'saga-system-bridge:response',
      (event: SagaSystemListenEvent<RustLikeSystemBridgeResponse>) => {
        const data = event.payload;
        debugComms('system:response:raw', data);

        if (!data || data.bridgeVersion !== SAGA_SYSTEM_BRIDGE_VERSION) {
          console.warn(
            '[Saga System SDK] Dropped malformed bridge response:',
            data,
          );
          return;
        }

        const pending = core.pendingRequests.get(data.id);
        if (!pending) {
          console.warn(
            '[Saga System SDK] Response for unknown request id:',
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
            new Error(
              data.error?.message || 'Unknown Saga system bridge error',
            ),
          );
        }
      },
    )
    .catch((error: unknown) => {
      console.error('Failed to subscribe to system bridge response:', error);
    });

  webview
    .listen('saga-system-bridge:event', (event: SagaSystemListenEvent) => {
      const data = event.payload;
      debugComms('system:event:raw', data);

      if (!isSystemRuntimeEventEnvelope(data)) {
        console.warn(
          '[Saga System SDK] Dropped malformed runtime event:',
          data,
        );
        return;
      }

      try {
        debugComms('system:event:dispatch', data);
        dispatchSystemRuntimeEvent(data);
      } catch (error: unknown) {
        console.error(
          'Failed to dispatch Saga system bridge runtime event:',
          error,
        );
      }
    })
    .catch((error: unknown) => {
      console.error('Failed to subscribe to system bridge event:', error);
    });

  void getSagaClient()
    .then((userClient) => {
      const systemExtension = {
        runtimeManager: {
          async listRuntimes() {
            return await callHost<Generated.SagaAppRuntimeRecordView[]>(
              'runtimeManager.listRuntimes',
            );
          },

          async focusRuntime(input: Generated.RuntimeTargetParams) {
            return await callHost<Generated.SagaAppRuntimeRecordView>(
              'runtimeManager.focusTaskbarRuntime',
              input,
            );
          },

          async hideRuntime(input: Generated.RuntimeTargetParams) {
            return await callHost<Generated.SagaAppRuntimeRecordView>(
              'runtimeManager.hideRuntime',
              input,
            );
          },

          async killRuntime(input: Generated.RuntimeTargetParams) {
            return await callHost<Generated.SystemKillRuntimeResult>(
              'runtimeManager.killRuntime',
              input,
            );
          },

          async getActiveTaskbarRuntime(): Promise<Generated.SagaAppRuntimeRecordView | null> {
            return await callHost<Generated.SagaAppRuntimeRecordView | null>(
              'runtimeManager.getActiveTaskbarRuntime',
            );
          },

          async hideSelf() {
            return await callHost<void>('runtimeManager.hideSelf');
          },

          async closeSelf() {
            return await callHost<void>('runtimeManager.closeSelf');
          },

          onRuntimesChanged(
            handler: (
              event: Generated.RuntimeManagerRuntimesChangedEvent,
            ) => void,
          ) {
            return onSystemRuntimeEventType<Generated.RuntimeManagerRuntimesChangedEvent>(
              'runtimeManager.runtimesChanged',
              handler,
            );
          },

          onActiveTaskbarRuntimeChanged(
            handler: (
              event: Generated.RuntimeManagerActiveTaskbarRuntimeChangedEvent,
            ) => void,
          ) {
            return onSystemRuntimeEventType<Generated.RuntimeManagerActiveTaskbarRuntimeChangedEvent>(
              'runtimeManager.activeTaskbarRuntimeChanged',
              handler,
            );
          },
        },

        appInstall: {
          async previewUrl(input: Generated.AppInstallPreviewUrlParams) {
            return await callHost<Generated.AppInstallPreviewUrlResult>(
              'appInstall.previewUrl',
              input,
            );
          },

          async previewZip(input: Generated.AppInstallPreviewZipParams) {
            return await callHost<Generated.AppInstallPreviewZipResult>(
              'appInstall.previewZip',
              input,
            );
          },

          async installUrl(input: Generated.AppInstallInstallUrlParams) {
            return await callHost<Generated.AppInstallInstallResult>(
              'appInstall.installUrl',
              input,
            );
          },

          async installZip(input: Generated.AppInstallInstallZipParams) {
            return await callHost<Generated.AppInstallInstallResult>(
              'appInstall.installZip',
              input,
            );
          },

          onDownloadProgress(
            handler: (event: Generated.AppInstallDownloadProgressEvent) => void,
          ) {
            return onSystemRuntimeEventType<Generated.AppInstallDownloadProgressEvent>(
              'appInstall.downloadProgress',
              handler,
            );
          },
        },

        appUpdate: {
          async getReviewContext(
            input: Generated.AppUpdateGetReviewContextParams,
          ) {
            return await callHost<Generated.AppUpdateReviewContext>(
              'appUpdate.getReviewContext',
              input,
            );
          },

          async applyUpdate(input: Generated.AppUpdateApplyUpdateParams) {
            return await callHost<Generated.AppUpdateApplyUpdateResult>(
              'appUpdate.applyUpdate',
              input,
            );
          },
        },

        capabilities: {
          async listUserDefinitions() {
            return await callHost<Generated.SagaAppCapabilityDefinitionView[]>(
              'capabilities.listUserDefinitions',
            );
          },
        },

        appPermissions: {
          async getReviewContext(
            input: Generated.AppPermissionsGetReviewContextParams,
          ) {
            return await callHost<Generated.AppPermissionsReviewContext>(
              'appPermissions.getReviewContext',
              input,
            );
          },

          async applyPermissions(
            input: Generated.AppPermissionsApplyPermissionsParams,
          ) {
            return await callHost<Generated.AppPermissionsApplyPermissionsResult>(
              'appPermissions.applyPermissions',
              input,
            );
          },
        },

        fileSystem: {
          async selectFile(input: Generated.FileSystemSelectFileParams) {
            return await callHost<Generated.FileSystemSelectFileResult>(
              'fileSystem.selectFile',
              input,
            );
          },
        },

        bridgeApprovals: {
          async listPending() {
            return await callHost<Generated.PendingBridgeApprovalView[]>(
              'bridgeApprovals.listPending',
            );
          },

          async resolve(input: Generated.ResolveBridgeApprovalArgs) {
            return await callHost<void>('bridgeApprovals.resolve', input);
          },

          onChanged(
            handler: (event: Generated.BridgeApprovalsChangedEvent) => void,
          ) {
            return onSystemRuntimeEventType<Generated.BridgeApprovalsChangedEvent>(
              'bridgeApprovals.changed',
              handler,
            );
          },
        },

        donations: {
          async getDetails(input: Generated.DonationGetDetailsParams) {
            return await callHost<Generated.DonationDetails>(
              'donations.getDetails',
              input,
            );
          },
        },

        sandbox: {
          async getState() {
            return await callHost<Generated.SandboxStateView>(
              'sandbox.getState',
            );
          },

          async rerunTests() {
            return await callHost<Generated.SandboxStateView>(
              'sandbox.rerunTests',
            );
          },

          onStateChanged(handler: (state: Generated.SandboxStateView) => void) {
            return onSystemRuntimeEventType<Generated.SandboxStateChangedEvent>(
              'sandbox.stateChanged',
              (event) => handler(event.state),
            );
          },
        },
        wallet: {
          async listWallets() {
            return await callHost<Generated.WalletListWalletsResult>(
              'wallet.listWallets',
            );
          },
        },
      };

      w.__SAGA_SYSTEM__ = mergeClients<SagaSystemClient>(
        '',
        userClient,
        systemExtension,
      );
    })
    .catch((error: unknown) => {
      console.error('Failed to initialize Saga system client:', error);
    });

  return true;
}

export async function getSagaSystemClient(): Promise<SagaSystemClient> {
  initSagaSystemRuntimeBridge();

  const w = getSagaWindow();

  if (w.__SAGA_SYSTEM__) {
    return w.__SAGA_SYSTEM__;
  }

  const started = Date.now();

  while (!w.__SAGA_SYSTEM__) {
    if (Date.now() - started > 5000) {
      throw new Error('Saga system bridge failed to initialize');
    }

    await new Promise((resolve) => window.setTimeout(resolve, 10));
  }

  return w.__SAGA_SYSTEM__;
}
