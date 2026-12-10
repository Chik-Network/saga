import type {
  SagaAppCapabilityDefinitionView,
  SagaAppCompatibility,
  SagaAppPackageManifestPreview,
  SagaAppUrlPreview,
} from 'saga-system-app-sdk';

export type InstallSource =
  | {
      kind: 'zip';
      zipPath: string;
      preview: SagaAppPackageManifestPreview;
      compatibility: SagaAppCompatibility;
    }
  | {
      kind: 'url';
      appUrl: string;
      preview: SagaAppUrlPreview;
      compatibility: SagaAppCompatibility;
    };

export type LoadState =
  | { kind: 'loading' }
  | { kind: 'selecting'; definitions: SagaAppCapabilityDefinitionView[] }
  | {
      kind: 'review';
      definitions: SagaAppCapabilityDefinitionView[];
      source: InstallSource;
    }
  | { kind: 'error'; error: string };
