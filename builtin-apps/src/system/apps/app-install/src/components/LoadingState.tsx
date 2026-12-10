import { AppModalShell } from 'saga-app-ui';

export function LoadingState() {
  return (
    <AppModalShell appName='Saga' title='Install app'>
      <div className='text-sm text-muted-foreground'>Loading installer…</div>
    </AppModalShell>
  );
}
