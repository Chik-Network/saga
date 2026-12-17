// ── Private base helpers ──────────────────────────────────────────────────────

function spacescanBase(isTestnet: boolean): string {
  return `https://${isTestnet ? 'testnet11.' : ''}spacescan.io`;
}

function explorerBase(isTestnet: boolean): string {
  // Chik Explorer currently serves mainnet only; testnet11 fall back to Spacescan for now.
  return isTestnet
    ? 'https://testnet11.spacescan.io'
    : 'https://explorer.chiknetwork.com';
}

function dexieBrowseBase(isTestnet: boolean): string {
  return `https://${isTestnet ? 'testnet.' : ''}dexie.space`;
}

function dexieApiBase(isTestnet: boolean): string {
  return `https://api${isTestnet ? '-testnet' : ''}.dexie.space`;
}

function mintGardenBrowseBase(isTestnet: boolean): string {
  return `https://${isTestnet ? 'testnet.' : ''}mintgarden.io`;
}

function mintGardenApiBase(isTestnet: boolean): string {
  return `https://api${isTestnet ? '.testnet' : ''}.mintgarden.io`;
}

// ── Chik Explorer (coins) ────────────────────────────────────────────────────

export function explorerCoinUrl(coinId: string, isTestnet: boolean): string {
  const hex = coinId.replace(/^0x/i, '');
  return `${explorerBase(isTestnet)}/coin/0x${hex}`;
}

// ── Spacescan (NFT / collection pages; Chik Explorer does not have these yet) ─

export function spacescanNftUrl(
  launcherId: string,
  isTestnet: boolean,
): string {
  return `${spacescanBase(isTestnet)}/nft/${launcherId}`;
}

export function spacescanCollectionUrl(
  collectionId: string,
  isTestnet: boolean,
): string {
  return `${spacescanBase(isTestnet)}/collection/${collectionId}`;
}

// ── Dexie — browser ──────────────────────────────────────────────────────────

export function dexieOfferUrl(offerId: string, isTestnet: boolean): string {
  return `${dexieBrowseBase(isTestnet)}/offers/${offerId}`;
}

export function dexieAssetUrl(assetId: string, isTestnet: boolean): string {
  return `${dexieBrowseBase(isTestnet)}/offers/XCH/${assetId}`;
}

// ── Dexie — API ──────────────────────────────────────────────────────────────
// `path` must include the API version prefix (e.g. 'v1/offers', 'v3/prices/tickers').

export function dexieApiUrl(path: string, isTestnet: boolean): string {
  return `${dexieApiBase(isTestnet)}/${path}`;
}

// ── MintGarden — browser ─────────────────────────────────────────────────────

export function mintGardenOfferUrl(hash: string, isTestnet: boolean): string {
  return `${mintGardenBrowseBase(isTestnet)}/offers/${hash}`;
}

export function mintGardenNftUrl(id: string, isTestnet: boolean): string {
  return `${mintGardenBrowseBase(isTestnet)}/nfts/${id}`;
}

export function mintGardenCollectionUrl(
  id: string,
  isTestnet: boolean,
): string {
  return `${mintGardenBrowseBase(isTestnet)}/collections/${id}`;
}

export function mintGardenDidUrl(did: string, isTestnet: boolean): string {
  return `${mintGardenBrowseBase(isTestnet)}/${did}`;
}

// ── MintGarden — API ─────────────────────────────────────────────────────────
// `path` is the resource path without a leading slash (e.g. 'offer', 'offers/abc123').

export function mintGardenApiUrl(path: string, isTestnet: boolean): string {
  return `${mintGardenApiBase(isTestnet)}/${path}`;
}

// ── OfferCo — API ─────────────────────────────────────────────────────────

export function offerCoApiUrl(isTestnet: boolean): string {
  if (isTestnet) {
    console.warn(
      'OfferCo.com does not have a testnet API, but isTestnet was set to true. Proceeding with mainnet URL.',
    );
  }
  return 'https://offerco.de/api/v1/getoffer';
}

// ── GitHub ──────────────────────────────────────────────────────────────────

/** Saga's latest release. It leaves out drafts and prereleases. */
export const sagaLatestReleaseApiUrl =
  'https://api.github.com/repos/Chik-Network/saga/releases/latest';

/**
 * Raw version file used instead of the unauthenticated GitHub API, which is rate limited to
 * 60 requests/hour per IP and often returns 403 on shared/NAT addresses.
 */
export const sagaLatestVersionUrl =
  'https://raw.githubusercontent.com/Chik-Network/saga/main/src-tauri/tauri.conf.json';

export const sagaLatestReleasePageUrl =
  'https://github.com/Chik-Network/saga/releases/latest';

export function sagaReleasePageUrl(tag: string): string {
  return `https://github.com/Chik-Network/saga/releases/tag/${encodeURIComponent(tag)}`;
}
