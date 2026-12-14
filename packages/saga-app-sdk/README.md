# `saga-app-sdk`

TypeScript SDK for building apps that run inside [Saga Wallet](https://github.com/Chik-Network/saga).

> Saga Apps are a work in progress. APIs are mostly stable, but minor changes may still occur.

## Install

```sh
npm install saga-app-sdk
```

## Use the Saga client

```ts
import { getSagaClient } from 'saga-app-sdk';

const client = await getSagaClient();
```

The SDK also provides Saga runtime integration, generated bridge types, lifecycle hooks, and theme utilities.

## Finalize an app manifest

The package installs the `saga-app` command. Add a script to your app:

```json
{
  "scripts": {
    "saga:finalize": "saga-app finalize-manifest --source ./saga-manifest.json --dist ./dist"
  }
}
```

Build the app, then run:

```sh
npm run saga:finalize
```

This validates the source manifest, including any donation address, and writes the
finalized `saga-manifest.json` into the app's distribution directory.

### Exclude deployment-only files

Every file in the finalized manifest must be downloadable from the deployed app URL
with exactly the declared size and SHA-256 hash. Pass `--exclude <glob>` for files
that should not be part of a particular deployment's downloadable app snapshot. The
option can be repeated for multiple globs:

```json
{
  "scripts": {
    "saga:finalize": "saga-app finalize-manifest --source ./saga-manifest.json --dist ./dist --exclude _headers --exclude _redirects --exclude \"**/*.map\""
  }
}
```

There are no default exclusions. Paths use `/` separators and are relative to the
distribution directory. Exclusion options only control generation and are not
written to the finalized manifest.

## License

[Apache-2.0](https://github.com/Chik-Network/saga/blob/main/LICENSE)
