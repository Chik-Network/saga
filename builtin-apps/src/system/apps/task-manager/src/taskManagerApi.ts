import {
  getSagaSystemClient,
  type RuntimeManagerRuntimesChangedEvent,
  type RuntimeTargetParams,
  type SagaAppRuntimeRecordView,
  type SystemKillRuntimeResult,
} from 'saga-system-app-sdk';

const client = await getSagaSystemClient();

export type { SagaAppRuntimeRecordView as RuntimeRecord };

export function onRuntimesChanged(
  handler: (event: RuntimeManagerRuntimesChangedEvent) => void,
): () => void {
  return client.runtimeManager.onRuntimesChanged(handler);
}

export async function listRuntimes(): Promise<SagaAppRuntimeRecordView[]> {
  return await client.runtimeManager.listRuntimes();
}

export async function focusRuntime(
  appId: string,
): Promise<SagaAppRuntimeRecordView> {
  return await client.runtimeManager.focusRuntime({
    appId,
  } satisfies RuntimeTargetParams);
}

export async function hideRuntime(
  appId: string,
): Promise<SagaAppRuntimeRecordView> {
  return await client.runtimeManager.hideRuntime({
    appId,
  } satisfies RuntimeTargetParams);
}

export async function killRuntime(
  appId: string,
): Promise<SystemKillRuntimeResult> {
  return await client.runtimeManager.killRuntime({
    appId,
  } satisfies RuntimeTargetParams);
}
