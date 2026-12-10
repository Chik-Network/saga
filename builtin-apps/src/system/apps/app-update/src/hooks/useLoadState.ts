import { useCallback, useEffect, useRef, useState } from 'react';
import { formatSagaError, useSagaSystemClient } from 'saga-system-app-sdk';
import type { LoadState, Mode } from '../types';

export function useLoadState() {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const saga = useSagaSystemClient();
  const latestLoad = useRef(0);

  const reload = useCallback(async () => {
    const loadId = latestLoad.current + 1;
    latestLoad.current = loadId;
    setState({ kind: 'loading' });

    try {
      const params = new URLSearchParams(window.location.search);
      const appId = params.get('appId');
      const mode = (params.get('mode') ?? 'review-update') as Mode;

      if (!appId) {
        if (latestLoad.current === loadId) {
          setState({ kind: 'error', error: 'Missing appId' });
        }
        return;
      }

      const [definitions, walletsResult] = await Promise.all([
        saga.capabilities.listUserDefinitions(),
        saga.wallet.listWallets(),
      ]);

      if (mode === 'review-permissions') {
        const permissionsContext = await saga.appPermissions.getReviewContext({
          appId,
        });

        if (latestLoad.current !== loadId) return;

        setState({
          kind: 'ready',
          mode,
          app: permissionsContext.app,
          permissionsContext,
          updateContext: null,
          definitions,
          wallets: walletsResult.wallets,
        });
        return;
      }

      const updateContext = await saga.appUpdate.getReviewContext({ appId });

      if (latestLoad.current !== loadId) return;

      setState({
        kind: 'ready',
        mode: 'review-update',
        updateContext,
        permissionsContext: null,
        definitions,
        wallets: walletsResult.wallets,
      });
    } catch (err) {
      if (latestLoad.current === loadId) {
        setState({ kind: 'error', error: formatSagaError(err) });
      }
    }
  }, [saga]);

  useEffect(() => {
    void reload();

    return () => {
      latestLoad.current += 1;
    };
  }, [reload]);

  return { state, reload };
}
