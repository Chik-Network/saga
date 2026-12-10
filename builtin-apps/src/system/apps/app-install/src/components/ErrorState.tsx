import { AppModalShell } from 'saga-app-ui';

export function ErrorState({ error }: { error: string }) {
  return (
    <AppModalShell appName='Saga' title='Install app failed'>
      <div className='rounded-xl border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive'>
        {error}
      </div>
    </AppModalShell>
  );
}
