import {
  getSagaSystemClient,
  type SagaGrantedPermissionsInput,
  type SagaAppWalletScope,
  type WalletListWalletsResult,
  type AppInstallDownloadProgressEvent,
} from 'saga-system-app-sdk';
import type { InstallSource } from './types';

export async function closeSelf() {
  const client = await getSagaSystemClient();
  void client.runtimeManager.closeSelf();
}

export async function listWallets(): Promise<WalletListWalletsResult> {
  const client = await getSagaSystemClient();
  return await client.wallet.listWallets();
}

export async function previewUrl(appUrl: string): Promise<InstallSource> {
  const client = await getSagaSystemClient();
  const result = await client.appInstall.previewUrl({ appUrl });

  return {
    kind: 'url',
    appUrl: result.preview.appUrl,
    preview: result.preview,
    compatibility: result.compatibility,
  };
}

export async function selectAndPreviewZip(): Promise<InstallSource | null> {
  const client = await getSagaSystemClient();

  const selected = await client.fileSystem.selectFile({
    title: 'Select Saga app package',
    filters: [{ name: 'Zip Archive', extensions: ['zip'] }],
  });

  if (!selected.path) {
    return null;
  }

  const result = await client.appInstall.previewZip({
    zipPath: selected.path,
  });

  return {
    kind: 'zip',
    zipPath: selected.path,
    preview: result.preview,
    compatibility: result.compatibility,
  };
}

export async function installSource(
  source: InstallSource,
  grantedPermissions: SagaGrantedPermissionsInput,
  walletScope: SagaAppWalletScope,
  onDownloadProgress?: (event: AppInstallDownloadProgressEvent) => void,
) {
  const client = await getSagaSystemClient();
  const unsubscribe = onDownloadProgress
    ? client.appInstall.onDownloadProgress(onDownloadProgress)
    : undefined;

  try {
    if (source.kind === 'zip') {
      await client.appInstall.installZip({
        zipPath: source.zipPath,
        grantedPermissions,
        walletScope,
      });
    } else {
      await client.appInstall.installUrl({
        appUrl: source.appUrl,
        grantedPermissions,
        walletScope,
      });
    }
  } finally {
    unsubscribe?.();
  }
}
