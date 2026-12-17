import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  sagaLatestReleaseApiUrl,
  sagaLatestReleasePageUrl,
  sagaLatestVersionUrl,
} from './urls';
import { fetchLatestRelease, isNewerVersion, parseVersion } from './updates';

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe('parseVersion', () => {
  it('parses versions with and without a leading v', () => {
    expect(parseVersion('v0.13.1')).toEqual({
      numbers: [0, 13, 1],
      prerelease: null,
    });
    expect(parseVersion('1.2.3-rc.1')).toEqual({
      numbers: [1, 2, 3],
      prerelease: 'rc.1',
    });
  });

  it('rejects anything that is not a version', () => {
    expect(parseVersion('latest')).toBeNull();
    expect(parseVersion('1.2')).toBeNull();
    expect(parseVersion('v1.2.3/../evil')).toBeNull();
  });
});

describe('isNewerVersion', () => {
  it('compares each part numerically', () => {
    expect(isNewerVersion('0.14.0', '0.13.1')).toBe(true);
    expect(isNewerVersion('0.13.10', '0.13.9')).toBe(true);
    expect(isNewerVersion('1.0.0', '0.99.99')).toBe(true);
    expect(isNewerVersion('0.13.1', '0.13.1')).toBe(false);
    expect(isNewerVersion('0.13.0', '0.13.1')).toBe(false);
  });

  it('treats a release as newer than its prerelease', () => {
    expect(isNewerVersion('0.14.0', '0.14.0-rc.1')).toBe(true);
    expect(isNewerVersion('0.14.0-rc.2', '0.14.0-rc.1')).toBe(false);
    expect(isNewerVersion('0.14.0-rc.1', '0.14.0')).toBe(false);
  });

  it('never reports an update for an unparseable version', () => {
    expect(isNewerVersion('garbage', '0.13.1')).toBe(false);
    expect(isNewerVersion('0.14.0', 'garbage')).toBe(false);
  });
});

describe('fetchLatestRelease', () => {
  it('uses the raw version file first and links to the latest release page', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(new Response(JSON.stringify({ version: '0.14.0' })));
    vi.stubGlobal('fetch', fetchMock);

    await expect(fetchLatestRelease()).resolves.toEqual({
      version: '0.14.0',
      url: sagaLatestReleasePageUrl,
    });
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(fetchMock).toHaveBeenCalledWith(
      sagaLatestVersionUrl,
      expect.anything(),
    );
  });

  it('falls back to the GitHub API when the raw file fails (e.g. rate limited API is not needed)', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(new Response('', { status: 503 }))
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            tag_name: 'v0.14.0',
            html_url: 'https://example.com/elsewhere',
          }),
        ),
      );
    vi.stubGlobal('fetch', fetchMock);

    await expect(fetchLatestRelease()).resolves.toEqual({
      version: '0.14.0',
      url: 'https://github.com/Chik-Network/saga/releases/tag/v0.14.0',
    });
    expect(fetchMock).toHaveBeenNthCalledWith(
      1,
      sagaLatestVersionUrl,
      expect.anything(),
    );
    expect(fetchMock).toHaveBeenNthCalledWith(
      2,
      sagaLatestReleaseApiUrl,
      expect.anything(),
    );
  });

  it('rejects when both the raw file and the API fail', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response('{"message":"API rate limit exceeded"}', {
        status: 403,
      }),
    );
    vi.stubGlobal('fetch', fetchMock);

    await expect(fetchLatestRelease()).rejects.toThrow('403');
    expect(fetchMock).toHaveBeenCalledTimes(2);
  });

  it('rejects malformed responses', async () => {
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValue(
          new Response(JSON.stringify({ version: 'nightly' })),
        ),
    );
    await expect(fetchLatestRelease()).rejects.toThrow(
      'unexpected value: nightly',
    );
  });

  it('gives up on a request that hangs', async () => {
    vi.useFakeTimers();
    vi.stubGlobal(
      'fetch',
      vi.fn(
        (_url: string, init: RequestInit) =>
          new Promise((_resolve, reject) => {
            init.signal?.addEventListener('abort', () =>
              reject(new DOMException('Aborted', 'AbortError')),
            );
          }),
      ),
    );

    let settled = false;
    const result = fetchLatestRelease().finally(() => {
      settled = true;
    });
    const rejected = expect(result).rejects.toThrow('Aborted');

    await vi.advanceTimersByTimeAsync(14_999);
    expect(settled).toBe(false);

    await vi.advanceTimersByTimeAsync(1);
    await rejected;
  });
});
