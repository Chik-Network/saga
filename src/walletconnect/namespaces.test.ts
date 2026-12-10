import { describe, expect, it } from 'vitest';
import { approveChikNamespace } from './namespaces';

const chains = ['chik:mainnet'];

describe('approveChikNamespace', () => {
  it('approves only the methods Saga implements from a current client', () => {
    // WalletConnect 2.x clients move every required namespace into the
    // optional ones before proposing a session.
    expect(
      approveChikNamespace(
        {},
        {
          chik: {
            chains,
            methods: [
              'chip0002_getAssetBalance',
              'chik_getWalletBalance',
              'chik_createOffer',
            ],
            events: [],
          },
        },
      ).methods,
    ).toEqual(['chip0002_getAssetBalance', 'chik_createOffer']);
  });

  it('approves only the optional methods Saga implements', () => {
    expect(
      approveChikNamespace(
        { chik: { chains, methods: ['chip0002_getAssetBalance'], events: [] } },
        {
          chik: {
            chains,
            methods: ['chik_getNfts', 'chik_notAMethod', 'toString'],
            events: [],
          },
        },
      ).methods,
    ).toEqual(['chip0002_getAssetBalance', 'chik_getNfts']);
  });

  it('approves every required method, even one Saga lacks', () => {
    // The WalletConnect client refuses an approval missing a required method.
    expect(
      approveChikNamespace(
        {
          chik: {
            chains,
            methods: ['chik_notAMethod', 'chip0002_chainId'],
            events: ['chainChanged'],
          },
        },
        {},
      ),
    ).toEqual({
      methods: ['chik_notAMethod', 'chip0002_chainId'],
      events: ['chainChanged'],
    });
  });

  it('lists a method asked for twice once', () => {
    expect(
      approveChikNamespace(
        { chik: { chains, methods: ['chik_getNfts'], events: [] } },
        { chik: { chains, methods: ['chik_getNfts'], events: [] } },
      ).methods,
    ).toEqual(['chik_getNfts']);
  });

  it('filters a proposal with only optional methods', () => {
    expect(
      approveChikNamespace(
        {},
        {
          chik: {
            chains: ['chik:testnet'],
            methods: ['chik_getAddress', 'chik_notAMethod'],
            events: ['chainChanged'],
          },
        },
      ),
    ).toEqual({ methods: ['chik_getAddress'], events: [] });
  });

  it('rejects a proposal without a chik namespace', () => {
    expect(() =>
      approveChikNamespace(
        { eip155: { chains: ['eip155:1'], methods: [], events: [] } },
        undefined,
      ),
    ).toThrow('Missing required chik namespace');
  });

  it('rejects a chain Saga does not support', () => {
    expect(() =>
      approveChikNamespace(
        { chik: { chains: ['chik:other'], methods: [], events: [] } },
        {},
      ),
    ).toThrow('Chain not supported');
  });
});
