import type * as Generated from './generated-types';

export * from 'saga-app-sdk';
export * from './generated-types';

import type { SagaClient } from 'saga-app-sdk';

export type SagaSystemBridgeVersion = 'v1';

export type SagaSystemRuntimeManagerClient = {
  listRuntimes(): Promise<Generated.SagaAppRuntimeRecordView[]>;
  focusRuntime(
    input: Generated.RuntimeTargetParams,
  ): Promise<Generated.SagaAppRuntimeRecordView>;
  hideRuntime(
    input: Generated.RuntimeTargetParams,
  ): Promise<Generated.SagaAppRuntimeRecordView>;
  killRuntime(
    input: Generated.RuntimeTargetParams,
  ): Promise<Generated.SystemKillRuntimeResult>;
  getActiveTaskbarRuntime(): Promise<Generated.SagaAppRuntimeRecordView | null>;
  onRuntimesChanged(
    handler: (event: Generated.RuntimeManagerRuntimesChangedEvent) => void,
  ): () => void;
  onActiveTaskbarRuntimeChanged(
    handler: (
      event: Generated.RuntimeManagerActiveTaskbarRuntimeChangedEvent,
    ) => void,
  ): () => void;
  hideSelf(): Promise<void>;
  closeSelf(): Promise<void>;
};

export type SagaSystemCapabilitiesClient = {
  listUserDefinitions(): Promise<Generated.SagaAppCapabilityDefinitionView[]>;
};

export type SagaSystemAppPermissionsClient = {
  getReviewContext(
    input: Generated.AppPermissionsGetReviewContextParams,
  ): Promise<Generated.AppPermissionsReviewContext>;
  applyPermissions(
    input: Generated.AppPermissionsApplyPermissionsParams,
  ): Promise<Generated.AppPermissionsApplyPermissionsResult>;
};

export type SagaSystemAppInstallClient = {
  previewUrl(
    input: Generated.AppInstallPreviewUrlParams,
  ): Promise<Generated.AppInstallPreviewUrlResult>;
  previewZip(
    input: Generated.AppInstallPreviewZipParams,
  ): Promise<Generated.AppInstallPreviewZipResult>;
  installUrl(
    input: Generated.AppInstallInstallUrlParams,
  ): Promise<Generated.AppInstallInstallResult>;
  installZip(
    input: Generated.AppInstallInstallZipParams,
  ): Promise<Generated.AppInstallInstallResult>;
  onDownloadProgress(
    handler: (event: Generated.AppInstallDownloadProgressEvent) => void,
  ): () => void;
};

export type SagaSystemAppUpdateClient = {
  getReviewContext(
    input: Generated.AppUpdateGetReviewContextParams,
  ): Promise<Generated.AppUpdateReviewContext>;
  applyUpdate(
    input: Generated.AppUpdateApplyUpdateParams,
  ): Promise<Generated.AppUpdateApplyUpdateResult>;
};

export type SagaSystemFileSystemClient = {
  selectFile(
    input: Generated.FileSystemSelectFileParams,
  ): Promise<Generated.FileSystemSelectFileResult>;
};

export type SagaSystemBridgeApprovalsClient = {
  listPending(): Promise<Generated.PendingBridgeApprovalView[]>;
  resolve(input: Generated.ResolveBridgeApprovalArgs): Promise<void>;
  onChanged(
    handler: (event: Generated.BridgeApprovalsChangedEvent) => void,
  ): () => void;
};

export type SagaSystemDonationsClient = {
  getDetails(
    input: Generated.DonationGetDetailsParams,
  ): Promise<Generated.DonationDetails>;
};
export type SagaSandboxClient = {
  getState(): Promise<Generated.SandboxStateView>;
  rerunTests(): Promise<Generated.SandboxStateView>;
  onStateChanged(
    handler: (state: Generated.SandboxStateView) => void,
  ): () => void;
};
export type SagaWalletClient = {
  listWallets(): Promise<Generated.WalletListWalletsResult>;
};

export type SagaSystemClient = SagaClient & {
  runtimeManager: SagaSystemRuntimeManagerClient;
  capabilities: SagaSystemCapabilitiesClient;
  appPermissions: SagaSystemAppPermissionsClient;
  appInstall: SagaSystemAppInstallClient;
  appUpdate: SagaSystemAppUpdateClient;
  fileSystem: SagaSystemFileSystemClient;
  bridgeApprovals: SagaSystemBridgeApprovalsClient;
  donations: SagaSystemDonationsClient;
  sandbox: SagaSandboxClient;
  wallet: SagaWalletClient;
};
