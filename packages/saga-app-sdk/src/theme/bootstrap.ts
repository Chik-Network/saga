import type { SagaClient } from '../types';

let started = false;

export function bootstrapTheme(client: SagaClient) {
  if (started) return;
  started = true;

  void client.environment.theme.mountCssVars().catch((err) => {
    console.debug('[Saga SDK] Theme CSS vars not mounted:', err);
  });

  try {
    client.environment.theme.onChanged?.(() => {
      void client.environment.theme.mountCssVars().catch((err) => {
        console.debug('[Saga SDK] Theme CSS vars refresh failed:', err);
      });
    });
  } catch (err) {
    console.debug('[Saga SDK] Theme change listener not available:', err);
  }
}
