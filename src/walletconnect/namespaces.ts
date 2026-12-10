import { ProposalTypes } from '@walletconnect/types';
import { walletConnectCommands } from './commands';

const SUPPORTED_CHAINS = ['chik:testnet', 'chik:mainnet'];

export interface ChikNamespaceApproval {
  methods: string[];
  events: string[];
}

function isSupportedMethod(method: string) {
  return Object.prototype.hasOwnProperty.call(walletConnectCommands, method);
}

/**
 * Chooses what to approve of a dapp's proposed `chik` namespace, so that the
 * session tells the dapp which of the methods it asked for Saga implements.
 *
 * Current WalletConnect clients send every method as optional, and those are
 * approved only if Saga implements them. A required method, from an older
 * client, is always approved, since the WalletConnect client refuses an
 * approval that leaves one out; calling one Saga lacks fails, as it always
 * has. Saga emits no events, so optional events are left out.
 */
export function approveChikNamespace(
  requiredNamespaces: ProposalTypes.RequiredNamespaces,
  optionalNamespaces: ProposalTypes.OptionalNamespaces | undefined,
): ChikNamespaceApproval {
  const required = requiredNamespaces.chik;
  const optional = optionalNamespaces?.chik;

  if (!required && !optional) {
    throw new Error('Missing required chik namespace');
  }

  const chains = (required ?? optional)?.chains ?? [];
  if (!chains.some((chain) => SUPPORTED_CHAINS.includes(chain))) {
    throw new Error('Chain not supported');
  }

  const methods = new Set(required?.methods ?? []);
  for (const method of optional?.methods ?? []) {
    if (isSupportedMethod(method)) methods.add(method);
  }

  return {
    methods: [...methods],
    events: [...new Set(required?.events ?? [])],
  };
}
