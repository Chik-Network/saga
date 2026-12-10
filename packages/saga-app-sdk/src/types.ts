import type * as Generated from './generated-types';

export * from './generated-types';

export type SagaBridgeVersion = 'v1';

export type SagaBridgeSendPayload = {
  kind: string;
  [key: string]: unknown;
};

export type SagaBridgeSuccessResponse = {
  bridgeVersion: SagaBridgeVersion;
  id: string;
  ok: true;
  result: unknown;
};

export type SagaBridgeErrorResponse = {
  bridgeVersion: SagaBridgeVersion;
  id: string;
  ok: false;
  error: {
    code: string;
    message: string;
  };
};

export type SagaWalletClient = {
  onSelectedWalletChanged(
    handler: (event: Generated.SelectedWalletChangedEvent) => void,
  ): () => void;
  sendTransaction(
    input: Generated.WalletSendTransactionParams,
  ): Promise<Generated.WalletSendTransactionResult>;
  signMessage(
    input: Generated.WalletSignMessageParams,
  ): Promise<Generated.WalletSignMessageResult>;
  signCoinSpends(
    input: Generated.WalletSignCoinSpendsParams,
  ): Promise<Generated.WalletSignCoinSpendsResult>;
  createOffer(
    input: Generated.WalletCreateOfferParams,
  ): Promise<Generated.WalletCreateOfferResult>;
  getAssetBalance(
    input: Generated.WalletGetAssetBalanceParams,
  ): Promise<Generated.WalletGetAssetBalanceResult>;
  getAssetCoins(
    input: Generated.WalletGetAssetCoinsParams,
  ): Promise<Generated.WalletGetAssetCoinsResult>;
  filterUnlockedCoins(
    input: Generated.WalletFilterUnlockedCoinsParams,
  ): Promise<Generated.WalletFilterUnlockedCoinsResult>;
  getPublicKeys(
    input?: Generated.WalletGetPublicKeysParams,
  ): Promise<Generated.WalletGetPublicKeysResult>;
  getWallet(): Promise<Generated.GetWalletResponse>;
  getSecretKey(): Promise<Generated.GetSecretKeyResponse>;

  getSyncStatus(): Promise<Generated.GetSyncStatusResponse>;
  getVersion(): Promise<Generated.GetVersionResponse>;
  getPendingTransactions(): Promise<Generated.GetPendingTransactionsResponse>;
  getXchUsdPrice(): Promise<Generated.GetXchUsdPriceResponse>;

  checkAddress(
    input: Generated.CheckAddress,
  ): Promise<Generated.CheckAddressResponse>;
  getDerivations(
    input: Generated.GetDerivations,
  ): Promise<Generated.GetDerivationsResponse>;
  getSpendableCoinCount(
    input: Generated.GetSpendableCoinCount,
  ): Promise<Generated.GetSpendableCoinCountResponse>;
  getCoinsByIds(
    input: Generated.GetCoinsByIds,
  ): Promise<Generated.GetCoinsByIdsResponse>;
  getCoins(input: Generated.GetCoins): Promise<Generated.GetCoinsResponse>;
  getTransaction(
    input: Generated.GetTransaction,
  ): Promise<Generated.GetTransactionResponse>;
  getTransactions(
    input: Generated.GetTransactions,
  ): Promise<Generated.GetTransactionsResponse>;

  /** Requires `wallet.resolve_handle`. Sends the handle to the XCHandles API. */
  resolveHandle(
    input: Generated.ResolveHandle,
  ): Promise<Generated.ResolveHandleResponse>;
  /** Requires `wallet.resolve_handle`. Sends the handle to the XCHandles API. */
  getHandle(input: Generated.GetHandle): Promise<Generated.GetHandleResponse>;
  /** Requires `wallet.get_handles`. Reads known handles only; `refresh` is rejected. */
  getHandles(
    input: Generated.GetHandles,
  ): Promise<Generated.GetHandlesResponse>;
  /** Requires `wallet.get_handles`. Reads known handles only. */
  lookupAddressHandles(
    input: Generated.LookupAddressHandles,
  ): Promise<Generated.LookupAddressHandlesResponse>;

  /** Requires `wallet.get_contacts`. Reads the address book only. */
  getContacts(
    input: Generated.GetContacts,
  ): Promise<Generated.WalletGetContactsResult>;
  /** Requires `wallet.get_contacts`. Reads the address book only. */
  lookupAddressContacts(
    input: Generated.LookupAddressContacts,
  ): Promise<Generated.WalletLookupAddressContactsResult>;

  sendXch(
    input: Generated.WalletSendXchParams,
  ): Promise<Generated.TransactionResponse>;
};

export type SagaAppLifecycleClient = {
  onBeforeStop(
    handler: (event: Generated.BeforeStopEvent) => void | Promise<void>,
  ): () => void;
};

export type SagaAppClient = {
  bridgePing(): Promise<Generated.BridgePingResult>;
  bridgeSend(input: SagaBridgeSendPayload): Promise<Generated.BridgeSendResult>;
  getInfo(): Promise<Generated.AppGetInfoResult>;
  getCapabilities(): Promise<string[]>;
  /** @deprecated Use requestPermissionGrants instead. */
  requestCapabilityGrant(
    input: Generated.RequestCapabilityGrantParams,
  ): Promise<Generated.RequestCapabilityGrantResult>;
  /** @deprecated Use requestPermissionGrants instead. */
  requestNetworkWhitelistGrant(
    input: Generated.RequestNetworkWhitelistGrantParams,
  ): Promise<Generated.RequestNetworkWhitelistGrantResult>;
  requestPermissionGrants(
    input: Generated.RequestPermissionGrantsParams,
  ): Promise<Generated.RequestPermissionGrantsResult>;
  onGrantedCapabilitiesChange(
    handler: (event: Generated.GrantedCapabilitiesChangeEvent) => void,
  ): () => void;
  onGrantedNetworkWhitelistChange(
    handler: (event: Generated.GrantedNetworkWhitelistChangeEvent) => void,
  ): () => void;
  lifecycle: SagaAppLifecycleClient;
};

export type SagaEnvironmentThemeClient = {
  getCurrent(): Promise<Generated.EnvironmentThemeGetCurrentResult>;

  onChanged(
    handler: (event: Generated.EnvironmentThemeChangedEvent) => void,
  ): () => void;

  mountCssVars(): Promise<() => void>;
};

export type SagaEnvironmentClient = {
  theme: SagaEnvironmentThemeClient;
  getNetwork(): Promise<Generated.EnvironmentGetNetworkResult>;
  openExternalUrl(
    input: Generated.EnvironmentOpenExternalUrlParams,
  ): Promise<Generated.EnvironmentOpenExternalUrlResult>;
};

export type SagaClient = {
  initialAppInfo: Generated.AppGetInfoResult;
  app: SagaAppClient;
  wallet: SagaWalletClient;
  environment: SagaEnvironmentClient;
};

export type {
  RuntimeAckResult,
  ReadyToStopParams,
  SetBeforeStopListenerParams,
} from './generated-types';
