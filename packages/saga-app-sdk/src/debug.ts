type SagaDebugWindow = Window &
  typeof globalThis & {
    __SAGA_APPS_COMMS_DEBUG__?: boolean;
  };

export function sagaAppsCommsDebugEnabled(): boolean {
  if (typeof window === 'undefined') return false;

  return (window as SagaDebugWindow).__SAGA_APPS_COMMS_DEBUG__ === true;
}

export function debugComms(label: string, payload?: unknown) {
  if (!sagaAppsCommsDebugEnabled()) return;

  if (payload === undefined) {
    console.debug(`[Saga Comms] ${label}`);
    return;
  }

  console.debug(`[Saga Comms] ${label}`, payload);
}
