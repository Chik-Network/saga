# Saga AppsLaunchpad — Quick Start (WIP)

This is the fastest way to get a basic Saga App running.

> ⚠️ WIP: APIs are mostly stable, but expect small changes.

---

## 1. Install SDK

Right now the SDK is local:

```json
{
  "dependencies": {
    "saga-app-sdk": "file:../saga/packages/saga-app-sdk"
  }
}
```

Then:

```bash
npm install
```

---

## 2. Create `saga-manifest.json`

Copy the template from the example app:
https://github.com/Hadamcik/saga-permission-probe

Place it in your project root:

```
saga-manifest.json
```

Edit:

- app name
- permissions (capabilities)
- entry point

---

## 3. Build your app

Typical frontend build:

```bash
npm run build
```

Output should go to:

```
./dist
```

---

## 4. Finalize manifest

Generate the final manifest used by Saga:

```json
{
  "scripts": {
    "saga:finalize": "saga-app finalize-manifest --source ./saga-manifest.json --dist ./dist"
  }
}
```

Run:

```bash
npm run saga:finalize
```

To omit files that are not individually downloadable from the deployed app URL, add
repeatable `--exclude <glob>` options to the finalize command. For example, a
Cloudflare Pages deployment can omit its control files along with source maps:

```json
{
  "scripts": {
    "saga:finalize": "saga-app finalize-manifest --source ./saga-manifest.json --dist ./dist --exclude _headers --exclude _redirects --exclude \"**/*.map\""
  }
}
```

There are no default exclusions, and the CLI options are not copied to the finalized
manifest.

---

## 5. Load into Saga

Install into Saga using URL where your app is running and final `/saga-manifest.json` is accessible.

---

## Capabilities & API

Available capabilities and bridge methods:

- `docs/generated/user-*.md`

These define:

- what your app can request
- what the bridge allows you to do

---

## Example App

Full working example:

https://github.com/Hadamcik/saga-permission-probe

---

## Feedback

This is early — if something is confusing, missing, or breaks:
open an issue or reach out.
