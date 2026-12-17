import {
  sagaLatestReleaseApiUrl,
  sagaLatestReleasePageUrl,
  sagaLatestVersionUrl,
  sagaReleasePageUrl,
} from '@/lib/urls';

const REQUEST_TIMEOUT_MS = 15_000;

const VERSION_REGEX = /^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/;

interface ParsedVersion {
  numbers: [number, number, number];
  prerelease: string | null;
}

export interface LatestRelease {
  /** The release's version, without the tag's leading `v`. */
  version: string;
  /** The release's page on GitHub, which lists the downloads. */
  url: string;
}

export function parseVersion(version: string): ParsedVersion | null {
  const match = version.match(VERSION_REGEX);
  if (!match) return null;

  return {
    numbers: [Number(match[1]), Number(match[2]), Number(match[3])],
    prerelease: match[4] ?? null,
  };
}

/**
 * Whether `latest` is a newer version than `current`. A release is newer than a prerelease of the
 * same version, and two prereleases of the same version count as equal. Either version failing to
 * parse counts as not newer, so a malformed tag never prompts an update.
 */
export function isNewerVersion(latest: string, current: string): boolean {
  const a = parseVersion(latest);
  const b = parseVersion(current);
  if (!a || !b) return false;

  for (let i = 0; i < 3; i++) {
    if (a.numbers[i] !== b.numbers[i]) return a.numbers[i] > b.numbers[i];
  }

  return a.prerelease === null && b.prerelease !== null;
}

/**
 * Reads the version from the raw `tauri.conf.json` on main. raw.githubusercontent.com sends
 * `Access-Control-Allow-Origin: *`, is CDN-cached and has no 60/hour API rate limit. It also
 * reflects the version used by the app itself (`getVersion()`).
 */
async function fetchLatestVersionFromRaw(
  signal: AbortSignal,
): Promise<LatestRelease> {
  const response = await fetch(sagaLatestVersionUrl, {
    headers: { Accept: 'application/json' },
    cache: 'no-cache',
    signal,
  });

  if (!response.ok) {
    throw new Error(
      `raw.githubusercontent.com returned status ${response.status}`,
    );
  }

  const body: unknown = await response.json();
  const version =
    typeof body === 'object' && body !== null && 'version' in body
      ? body.version
      : undefined;

  if (typeof version !== 'string' || !parseVersion(version)) {
    throw new Error(`The latest version has an unexpected value: ${version}`);
  }

  return {
    version: version.replace(/^v/, ''),
    // The tag format can differ (`0.14.0` vs `v0.14.0`); the latest page always redirects correctly.
    url: sagaLatestReleasePageUrl,
  };
}

/** GitHub REST API fallback (unauthenticated; may hit the 60 requests/hour rate limit). */
async function fetchLatestReleaseFromApi(
  signal: AbortSignal,
): Promise<LatestRelease> {
  const response = await fetch(sagaLatestReleaseApiUrl, {
    headers: { Accept: 'application/vnd.github+json' },
    signal,
  });

  if (!response.ok) {
    throw new Error(`GitHub returned status ${response.status}`);
  }

  const body: unknown = await response.json();
  const tag =
    typeof body === 'object' && body !== null && 'tag_name' in body
      ? body.tag_name
      : undefined;

  if (typeof tag !== 'string' || !parseVersion(tag)) {
    throw new Error(`The latest release has an unexpected tag: ${tag}`);
  }

  // The page is built from the tag rather than taken from the response, so the app only ever
  // opens Saga's own releases page.
  return {
    version: tag.replace(/^v/, ''),
    url: sagaReleasePageUrl(tag),
  };
}

/** Asks GitHub for Saga's latest release (raw version file first, REST API as fallback). */
export async function fetchLatestRelease(): Promise<LatestRelease> {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);

  try {
    try {
      return await fetchLatestVersionFromRaw(controller.signal);
    } catch (rawError) {
      if (controller.signal.aborted) throw rawError;

      try {
        return await fetchLatestReleaseFromApi(controller.signal);
      } catch (apiError) {
        if (controller.signal.aborted) throw apiError;
        const rawMessage =
          rawError instanceof Error ? rawError.message : String(rawError);
        const apiMessage =
          apiError instanceof Error ? apiError.message : String(apiError);
        throw new Error(
          `Could not check for updates: ${rawMessage}; ${apiMessage}`,
        );
      }
    }
  } finally {
    clearTimeout(timeout);
  }
}
