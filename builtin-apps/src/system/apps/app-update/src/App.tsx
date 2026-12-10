import { SystemModalShell } from 'saga-app-ui';
import { useLoadState } from './hooks/useLoadState';
import { UpdateReviewBody } from './components/UpdateReviewBody';
import { PermissionsReviewBody } from './components/PermissionsReviewBody';
import { useSagaSystemClient } from 'saga-system-app-sdk';

export function App() {
  const saga = useSagaSystemClient();
  const { state, reload } = useLoadState();

  if (state.kind === 'loading') {
    return (
      <SystemModalShell>
        <div className='text-sm text-muted-foreground'>Loading review…</div>
      </SystemModalShell>
    );
  }

  if (state.kind === 'error') {
    return (
      <SystemModalShell>
        <div className='text-destructive'>{state.error}</div>
      </SystemModalShell>
    );
  }

  if (state.mode === 'review-permissions') {
    return <PermissionsReviewBody state={state} />;
  }

  const pendingUpdate =
    state.updateContext.target.kind === 'installed'
      ? state.updateContext.target.app.pendingUpdate
      : state.updateContext.target.pendingUpdate;

  return (
    <UpdateReviewBody
      key={pendingUpdate?.manifestHash ?? 'no-pending-update'}
      state={state}
      onReload={reload}
    />
  );
}
