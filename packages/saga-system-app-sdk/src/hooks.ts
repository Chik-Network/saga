import { getSagaSystemClient } from './runtime';

type SagaSystemClientResolved = Awaited<ReturnType<typeof getSagaSystemClient>>;

let sagaSystemClient: SagaSystemClientResolved | null = null;
let sagaSystemClientPromise: Promise<SagaSystemClientResolved> | null = null;

export function useSagaSystemClient(): SagaSystemClientResolved {
  if (sagaSystemClient) return sagaSystemClient;

  sagaSystemClientPromise ??= getSagaSystemClient().then((client) => {
    sagaSystemClient = client;
    return client;
  });

  throw sagaSystemClientPromise;
}
