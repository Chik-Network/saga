import { parseCommand, WalletConnectCommand } from './commands';
import {
  handleChainId,
  handleConnect,
  handleFilterUnlockedCoins,
  handleGetAssetBalance,
  handleGetAssetCoins,
  handleGetPublicKeys,
  handleSendTransaction,
  handleSignCoinSpends,
  handleSignMessage,
} from './commands/chip0002';
import {
  handleBulkMintNfts,
  handleGetAddress,
  handleGetNfts,
  handleGetWalletBalances,
  handleSend,
  handleSignMessageByAddress,
  handleUpdateCat,
} from './commands/high-level';
import { handleAddContact, handleGetContacts } from './commands/contacts';
import {
  handleGetHandle,
  handleGetOwnedHandles,
  handleResolveHandle,
} from './commands/xchandles';
import {
  handleCancelOffer,
  handleCreateOffer,
  handleCreatePartialOffer,
  handleGetAllOffers,
  handleGetOfferRecord,
  handleImportOffer,
  handleTakeOffer,
} from './commands/offers';
import { WalletConnectError } from './errors';
import { notifyOffersChanged } from '@/lib/offerChanges';
import { t } from '@lingui/core/macro';

export interface HandlerContext {
  promptIfEnabled: () => Promise<boolean>;
  /** True when the active wallet has no signing keys (cold/watch-only). */
  isReadOnly: boolean;
}

const SIGNING_COMMANDS = new Set<WalletConnectCommand>([
  'chip0002_signCoinSpends',
  'chip0002_signMessage',
  'chik_createOffer',
  'chik_createPartialOffer',
  'chik_takeOffer',
  'chik_cancelOffer',
  'chik_send',
  'chik_signMessageByAddress',
  'chik_bulkMintNfts',
]);

// Requests that can save, change or remove an offer in the wallet.
const OFFER_COMMANDS = new Set<WalletConnectCommand>([
  'chik_createOffer',
  'chik_createPartialOffer',
  'chik_importOffer',
  'chik_takeOffer',
  'chik_cancelOffer',
]);

// Lookups for which "not found" is an expected answer for the site, not a
// failure worth interrupting the user over. The site still gets the error.
const LOOKUP_COMMANDS = new Set<WalletConnectCommand>(['chik_getOfferRecord']);

/**
 * Whether a failed request should be shown to the user in Saga. A request the
 * user declined has already been dealt with, and a lookup that found nothing
 * was never seen by the user, so neither is shown.
 */
export function shouldShowRequestError(
  command: WalletConnectCommand,
  error: unknown,
): boolean {
  if (
    typeof error === 'object' &&
    error !== null &&
    'kind' in error &&
    error.kind === 'cancelled'
  ) {
    return false;
  }

  return !(
    LOOKUP_COMMANDS.has(command) &&
    error instanceof WalletConnectError &&
    error.code === 'not_found'
  );
}

const runCommand = async (
  command: WalletConnectCommand,
  params: unknown,
  context: HandlerContext,
) => {
  // Cancelling an offer off-chain only deletes it locally, so nothing is signed.
  const isOffChainCancel =
    command === 'chik_cancelOffer' &&
    (params as { offChain?: unknown } | null)?.offChain === true;

  if (
    context.isReadOnly &&
    SIGNING_COMMANDS.has(command) &&
    !isOffChainCancel
  ) {
    throw new Error(
      t`This wallet is read-only and cannot sign, so ${command} is not available`,
    );
  }

  switch (command) {
    case 'chip0002_connect':
      return await handleConnect();
    case 'chip0002_chainId':
      return await handleChainId();
    case 'chip0002_getPublicKeys':
      return await handleGetPublicKeys(parseCommand(command, params));
    case 'chip0002_filterUnlockedCoins':
      return await handleFilterUnlockedCoins(parseCommand(command, params));
    case 'chip0002_getAssetCoins':
      return await handleGetAssetCoins(parseCommand(command, params));
    case 'chip0002_getAssetBalance':
      return await handleGetAssetBalance(parseCommand(command, params));
    case 'chip0002_signCoinSpends':
      return await handleSignCoinSpends(parseCommand(command, params), context);
    case 'chip0002_signMessage':
      return await handleSignMessage(parseCommand(command, params), context);
    case 'chip0002_sendTransaction':
      return await handleSendTransaction(parseCommand(command, params));
    case 'chik_createOffer':
      return await handleCreateOffer(parseCommand(command, params), context);
    case 'chik_createPartialOffer':
      return await handleCreatePartialOffer(
        parseCommand(command, params),
        context,
      );
    case 'chik_importOffer':
      return await handleImportOffer(parseCommand(command, params));
    case 'chik_takeOffer':
      return await handleTakeOffer(parseCommand(command, params), context);
    case 'chik_cancelOffer':
      return await handleCancelOffer(parseCommand(command, params), context);
    case 'chik_getAllOffers':
      return await handleGetAllOffers(parseCommand(command, params));
    case 'chik_getOfferRecord':
      return await handleGetOfferRecord(parseCommand(command, params));
    case 'chik_getNfts':
      return await handleGetNfts(parseCommand(command, params));
    case 'chik_getWalletBalances':
      return await handleGetWalletBalances(parseCommand(command, params));
    case 'chik_send':
      return await handleSend(parseCommand(command, params), context);
    case 'chik_getAddress':
      return await handleGetAddress();
    case 'chik_signMessageByAddress':
      return await handleSignMessageByAddress(
        parseCommand(command, params),
        context,
      );
    case 'chik_bulkMintNfts':
      return await handleBulkMintNfts(parseCommand(command, params), context);
    case 'chik_updateCat':
      return await handleUpdateCat(parseCommand(command, params));
    case 'chik_resolveHandle':
      return await handleResolveHandle(parseCommand(command, params));
    case 'chik_getHandle':
      return await handleGetHandle(parseCommand(command, params));
    case 'chik_getOwnedHandles':
      return await handleGetOwnedHandles(parseCommand(command, params));
    case 'chik_getContacts':
      return await handleGetContacts(parseCommand(command, params));
    case 'chik_addContact':
      return await handleAddContact(parseCommand(command, params));
    default:
      throw new Error(`Unknown command: ${command}`);
  }
};

export const handleCommand = async (
  command: WalletConnectCommand,
  params: unknown,
  context: HandlerContext,
) => {
  const result = await runCommand(command, params, context);

  // So the Offers page shows the change right away, as it does for offers
  // made in Saga itself.
  if (OFFER_COMMANDS.has(command)) notifyOffersChanged();

  return result;
};
