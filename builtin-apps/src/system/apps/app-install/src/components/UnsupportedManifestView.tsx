import { AppModalShell } from 'saga-app-ui';
import { closeSelf } from '../api';
import type { InstallSource } from '../types';

export function UnsupportedManifestView({
  source,
  error,
}: {
  source: InstallSource;
  error: string | null;
}) {
  const preview =
    source.kind === 'zip' ? source.preview : source.preview.manifest;
  const partial = preview.kind === 'partial' ? preview : null;

  return (
    <AppModalShell
      appName={partial?.manifest_header.name ?? 'Saga app'}
      title='App cannot be installed'
      footer={
        <div className='flex justify-end'>
          <button
            className='rounded-md border border-border px-4 py-2 text-sm'
            onClick={closeSelf}
          >
            Close
          </button>
        </div>
      }
    >
      <div className='space-y-4 text-sm'>
        {partial ? (
          <>
            <div className='text-muted-foreground'>
              Requires Saga {partial.manifest_header.sagaVersion.min}
              {partial.manifest_header.sagaVersion.testedMax
                ? ` · tested up to ${partial.manifest_header.sagaVersion.testedMax}`
                : null}
            </div>

            <pre className='max-h-64 overflow-auto rounded-xl bg-muted p-3 text-xs whitespace-pre-wrap'>
              {partial.parse_error}
            </pre>
          </>
        ) : (
          <div className='text-destructive'>
            This app manifest cannot be installed by this Saga version.
          </div>
        )}

        {error ? (
          <div className='rounded-xl border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive'>
            {error}
          </div>
        ) : null}
      </div>
    </AppModalShell>
  );
}
