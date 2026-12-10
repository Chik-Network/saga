import type {
  AppPermissionsReviewContext,
  AppUpdateReviewContext,
  SagaAppCapabilityDefinitionView,
  SystemWalletView,
  UserSagaAppView,
} from 'saga-system-app-sdk';

export type Mode = 'review-update' | 'review-permissions';

export type LoadState =
  | { kind: 'loading' }
  | { kind: 'error'; error: string }
  | {
      kind: 'ready';
      mode: 'review-permissions';
      app: UserSagaAppView;
      updateContext: null;
      permissionsContext: AppPermissionsReviewContext;
      definitions: SagaAppCapabilityDefinitionView[];
      wallets: SystemWalletView[];
    }
  | {
      kind: 'ready';
      mode: 'review-update';
      updateContext: AppUpdateReviewContext;
      permissionsContext: null;
      definitions: SagaAppCapabilityDefinitionView[];
      wallets: SystemWalletView[];
    };
