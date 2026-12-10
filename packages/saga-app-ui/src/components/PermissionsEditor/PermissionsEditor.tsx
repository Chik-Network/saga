import { useMemo, useState } from 'react';
import type {
  SagaAppCapabilityDefinitionView,
  SagaGrantedPermissionsInput,
  SagaGrantedPermissionsView,
  SagaNetworkWhitelistEntry,
  SystemSagaAppView,
  UserBridgeCapability,
  UserSagaAppView,
  UserSagaAppPendingUpdateView,
} from 'saga-system-app-sdk';
import type { NetworkPermissionScheme, PermissionEntry } from './types';
import {
  buildCapabilityEntries,
  buildNetworkEntries,
  capabilityDefinitionMap,
  isUserGrantableCapability,
  sortPermissionEntries,
} from './permissionEntries';
import { buildGroupedPermissionTree } from './permissionTree';
import { networkKey, sortNetworkEntries } from './utils';
import { PermissionSection } from './PermissionSection';

interface AppPermissionEditorProps {
  app: UserSagaAppView | SystemSagaAppView;
  grantedPermissions: SagaGrantedPermissionsView;
  capabilityDefinitions: SagaAppCapabilityDefinitionView[];
  onGrantedPermissionsChange?: (next: SagaGrantedPermissionsInput) => void;
  editable?: boolean;
  emptyText?: string;
}

interface UpdateDecisionPermissionEditorProps {
  pendingUpdate?: UserSagaAppPendingUpdateView | null;
  capabilityDefinitions: SagaAppCapabilityDefinitionView[];
  emptyText?: string;
}

export interface PermissionEditorProps {
  requestedPermissions: RequestedPermissionsView;
  grantedPermissions: SagaGrantedPermissionsView;
  capabilityDefinitions: SagaAppCapabilityDefinitionView[];
  onGrantedPermissionsChange?: (next: SagaGrantedPermissionsInput) => void;
  editable?: boolean;
  emptyText?: string;
  requiredSectionTitle?: string;
}

export type RequestedPermissionsView = {
  capabilities?: {
    required?: UserBridgeCapability[];
    optional?: UserBridgeCapability[];
  };
  network?: {
    whitelist?: {
      required?: SagaNetworkWhitelistEntry[];
      optional?: SagaNetworkWhitelistEntry[];
    };
    whitelistByNetwork?: Partial<
      Record<
        string,
        {
          required?: SagaNetworkWhitelistEntry[];
          optional?: SagaNetworkWhitelistEntry[];
        }
      >
    >;
  };
};

type NetworkWhitelistByNetwork = Partial<
  Record<string, SagaNetworkWhitelistEntry[]>
>;

export function AppPermissionEditor({
  app,
  grantedPermissions,
  capabilityDefinitions,
  onGrantedPermissionsChange,
  editable = true,
  emptyText,
}: AppPermissionEditorProps) {
  return (
    <PermissionEditor
      requestedPermissions={
        app.common.activeSnapshot.manifest.permissions ?? {}
      }
      grantedPermissions={grantedPermissions}
      capabilityDefinitions={capabilityDefinitions}
      onGrantedPermissionsChange={onGrantedPermissionsChange}
      editable={editable}
      emptyText={emptyText}
    />
  );
}

export function UpdateDecisionPermissionEditor({
  pendingUpdate,
  capabilityDefinitions,
  emptyText = 'This update does not require any new permissions.',
}: UpdateDecisionPermissionEditorProps) {
  const decision = pendingUpdate?.decision;

  const grantedPermissions = useMemo<SagaGrantedPermissionsView>(() => {
    if (decision?.kind !== 'review') {
      return emptyGrantedPermissions();
    }

    return {
      capabilities: decision.requiredUserGrantableCapabilities ?? [],
      network: {
        whitelist: decision.requiredNetworkWhitelist ?? [],
        whitelistByNetwork: decision.requiredNetworkWhitelistByNetwork ?? {},
      },
    };
  }, [decision]);

  const requestedPermissions = useMemo<RequestedPermissionsView>(() => {
    if (decision?.kind !== 'review') {
      return {};
    }

    return {
      capabilities: {
        required: decision.requiredUserGrantableCapabilities ?? [],
        optional: [],
      },
      network: {
        whitelist: {
          required: decision.requiredNetworkWhitelist ?? [],
          optional: [],
        },
        whitelistByNetwork: Object.fromEntries(
          Object.entries(decision.requiredNetworkWhitelistByNetwork ?? {}).map(
            ([networkId, entries]) => [
              networkId,
              {
                required: entries,
                optional: [],
              },
            ],
          ),
        ),
      },
    };
  }, [decision]);

  return (
    <PermissionEditor
      requestedPermissions={requestedPermissions}
      grantedPermissions={grantedPermissions}
      capabilityDefinitions={capabilityDefinitions}
      editable={false}
      emptyText={emptyText}
    />
  );
}

export function PermissionEditor({
  requestedPermissions,
  grantedPermissions,
  capabilityDefinitions,
  onGrantedPermissionsChange,
  editable = true,
  emptyText = 'This app does not request any permissions.',
  requiredSectionTitle = 'Required permissions',
}: PermissionEditorProps) {
  const definitionsByKey = useMemo(
    () => capabilityDefinitionMap(capabilityDefinitions),
    [capabilityDefinitions],
  );

  const grantedCapabilities = useMemo(
    () => grantedPermissions.capabilities ?? [],
    [grantedPermissions.capabilities],
  );

  const grantedNetworkWhitelist = useMemo<SagaNetworkWhitelistEntry[]>(
    () => grantedPermissions.network.whitelist ?? [],
    [grantedPermissions.network.whitelist],
  );

  const grantedNetworkWhitelistByNetwork = useMemo<NetworkWhitelistByNetwork>(
    () => grantedPermissions.network.whitelistByNetwork ?? {},
    [grantedPermissions.network.whitelistByNetwork],
  );

  const requestedRequiredCapabilities =
    requestedPermissions.capabilities?.required ?? [];

  const requestedOptionalCapabilities =
    requestedPermissions.capabilities?.optional ?? [];

  const requestedRequiredNetwork =
    requestedPermissions.network?.whitelist?.required ?? [];

  const requestedOptionalNetwork =
    requestedPermissions.network?.whitelist?.optional ?? [];

  const requestedNetworkByNetwork =
    requestedPermissions.network?.whitelistByNetwork ?? {};

  const userGrantableRequiredCapabilities = useMemo(
    () =>
      requestedRequiredCapabilities.filter((capability) =>
        isUserGrantableCapability(capability, definitionsByKey),
      ),
    [requestedRequiredCapabilities, definitionsByKey],
  );

  const requiredEntries = useMemo(() => {
    const capabilityEntries = buildCapabilityEntries(
      requestedRequiredCapabilities,
      [],
      grantedCapabilities,
      definitionsByKey,
    );

    const sharedNetworkEntries = buildNetworkEntries(
      requestedRequiredNetwork,
      requestedOptionalNetwork,
      grantedNetworkWhitelist,
      'required',
      null,
    );

    const networkSpecificEntries = Object.entries(
      requestedNetworkByNetwork,
    ).flatMap(([networkId, whitelist]) =>
      buildNetworkEntries(
        whitelist?.required ?? [],
        whitelist?.optional ?? [],
        grantedNetworkWhitelistByNetwork[networkId] ?? [],
        'required',
        networkId,
      ),
    );

    return sortPermissionEntries([
      ...capabilityEntries,
      ...sharedNetworkEntries,
      ...networkSpecificEntries,
    ]);
  }, [
    requestedRequiredCapabilities,
    grantedCapabilities,
    requestedRequiredNetwork,
    requestedOptionalNetwork,
    grantedNetworkWhitelist,
    requestedNetworkByNetwork,
    grantedNetworkWhitelistByNetwork,
    definitionsByKey,
  ]);

  const optionalEntries = useMemo(() => {
    const capabilityEntries = buildCapabilityEntries(
      [],
      requestedOptionalCapabilities,
      grantedCapabilities,
      definitionsByKey,
    );

    const sharedNetworkEntries = buildNetworkEntries(
      requestedRequiredNetwork,
      requestedOptionalNetwork,
      grantedNetworkWhitelist,
      'optional',
      null,
    );

    const networkSpecificEntries = Object.entries(
      requestedNetworkByNetwork,
    ).flatMap(([networkId, whitelist]) =>
      buildNetworkEntries(
        whitelist?.required ?? [],
        whitelist?.optional ?? [],
        grantedNetworkWhitelistByNetwork[networkId] ?? [],
        'optional',
        networkId,
      ),
    );

    return sortPermissionEntries([
      ...capabilityEntries,
      ...sharedNetworkEntries,
      ...networkSpecificEntries,
    ]);
  }, [
    requestedOptionalCapabilities,
    grantedCapabilities,
    requestedRequiredNetwork,
    requestedOptionalNetwork,
    grantedNetworkWhitelist,
    requestedNetworkByNetwork,
    grantedNetworkWhitelistByNetwork,
    definitionsByKey,
  ]);

  function emitGrantedPermissions(next: SagaGrantedPermissionsInput) {
    onGrantedPermissionsChange?.(next);
  }

  function keyToNetworkEntry(key: string): SagaNetworkWhitelistEntry | null {
    const [scheme, host] = key.split('://');

    if (!scheme || !host) {
      return null;
    }

    return { scheme, host };
  }

  function handleToggleEntry(
    entry: PermissionEntry,
    nextGranted: boolean,
    scheme?: NetworkPermissionScheme,
  ) {
    if (!editable) {
      return;
    }

    if (entry.kind === 'capability') {
      if (entry.required) {
        return;
      }

      const nextSet = new Set<UserBridgeCapability>(grantedCapabilities);

      if (nextGranted) {
        nextSet.add(entry.capability);
      } else {
        nextSet.delete(entry.capability);
      }

      for (const requiredCapability of userGrantableRequiredCapabilities) {
        nextSet.add(requiredCapability);
      }

      emitGrantedPermissions({
        capabilities: [...nextSet].sort((a, b) => a.localeCompare(b)),
        network: {
          whitelist: grantedNetworkWhitelist,
          whitelistByNetwork: grantedNetworkWhitelistByNetwork,
        },
      });

      return;
    }

    if (!scheme) {
      return;
    }

    const networkId = entry.networkId;

    const currentWhitelist: SagaNetworkWhitelistEntry[] =
      networkId === null
        ? grantedNetworkWhitelist
        : (grantedNetworkWhitelistByNetwork[networkId] ?? []);

    const requiredNetwork: SagaNetworkWhitelistEntry[] =
      networkId === null
        ? requestedRequiredNetwork
        : (requestedNetworkByNetwork[networkId]?.required ?? []);

    const nextKeys = new Set<string>(
      currentWhitelist.map((item) => networkKey(item)),
    );

    for (const requiredEntry of requiredNetwork) {
      nextKeys.add(networkKey(requiredEntry));
    }

    const httpKey = `http://${entry.host}`;
    const httpsKey = `https://${entry.host}`;
    const wssKey = `wss://${entry.host}`;

    if (scheme === 'http') {
      if (nextGranted) {
        nextKeys.add(httpKey);
      } else {
        nextKeys.delete(httpKey);
      }
    }

    if (scheme === 'https') {
      if (nextGranted) {
        nextKeys.add(httpsKey);
      } else if (!nextKeys.has(wssKey)) {
        nextKeys.delete(httpsKey);
      }
    }

    if (scheme === 'wss') {
      if (nextGranted) {
        nextKeys.add(wssKey);
      } else {
        nextKeys.delete(wssKey);
      }
    }

    const requestedKeys =
      networkId === null
        ? new Set([
            ...requestedRequiredNetwork.map(networkKey),
            ...requestedOptionalNetwork.map(networkKey),
          ])
        : new Set([
            ...(requestedNetworkByNetwork[networkId]?.required ?? []).map(
              networkKey,
            ),
            ...(requestedNetworkByNetwork[networkId]?.optional ?? []).map(
              networkKey,
            ),
          ]);

    for (const key of Array.from(nextKeys)) {
      if (!requestedKeys.has(key)) {
        nextKeys.delete(key);
      }
    }

    const nextWhitelist = Array.from(nextKeys)
      .map(keyToNetworkEntry)
      .filter((item): item is SagaNetworkWhitelistEntry => item !== null);

    if (networkId !== null) {
      emitGrantedPermissions({
        capabilities: grantedCapabilities,
        network: {
          whitelist: grantedNetworkWhitelist,
          whitelistByNetwork: {
            ...grantedNetworkWhitelistByNetwork,
            [networkId]: sortNetworkEntries(nextWhitelist),
          },
        },
      });

      return;
    }

    emitGrantedPermissions({
      capabilities: grantedCapabilities,
      network: {
        whitelist: sortNetworkEntries(nextWhitelist),
        whitelistByNetwork: grantedNetworkWhitelistByNetwork,
      },
    });
  }

  return (
    <PermissionSections
      requiredEntries={requiredEntries}
      optionalEntries={optionalEntries}
      editable={editable}
      emptyText={emptyText}
      requiredSectionTitle={requiredSectionTitle}
      onToggleEntry={handleToggleEntry}
    />
  );
}

function PermissionSections({
  requiredEntries,
  optionalEntries,
  editable,
  emptyText,
  requiredSectionTitle,
  onToggleEntry,
}: {
  requiredEntries: PermissionEntry[];
  optionalEntries: PermissionEntry[];
  editable: boolean;
  emptyText: string;
  requiredSectionTitle: string;
  onToggleEntry: (
    entry: PermissionEntry,
    nextGranted: boolean,
    scheme?: NetworkPermissionScheme,
  ) => void;
}) {
  const [showAllOptional, setShowAllOptional] = useState(false);

  const grantedOptionalEntries = useMemo(
    () => optionalEntries.filter((entry) => entry.granted),
    [optionalEntries],
  );

  const ungrantedOptionalEntries = useMemo(
    () => optionalEntries.filter((entry) => !entry.granted),
    [optionalEntries],
  );

  const visibleOptionalEntries = useMemo(
    () => (showAllOptional ? optionalEntries : grantedOptionalEntries),
    [showAllOptional, optionalEntries, grantedOptionalEntries],
  );

  const requiredGroups = useMemo(
    () => buildGroupedPermissionTree(requiredEntries),
    [requiredEntries],
  );

  const optionalGroups = useMemo(
    () => buildGroupedPermissionTree(visibleOptionalEntries),
    [visibleOptionalEntries],
  );

  if (requiredEntries.length === 0 && optionalEntries.length === 0) {
    return (
      <div className='rounded-xl border border-border px-3 py-4 text-sm text-muted-foreground'>
        {emptyText}
      </div>
    );
  }

  return (
    <div className='space-y-4'>
      {requiredGroups.length > 0 ? (
        <PermissionSection
          title={requiredSectionTitle}
          groups={requiredGroups}
          editable={editable}
          onToggleEntry={onToggleEntry}
        />
      ) : null}

      {optionalEntries.length > 0 ? (
        <PermissionSection
          title='Optional permissions'
          groups={optionalGroups}
          editable={editable}
          separated={requiredGroups.length > 0}
          onToggleEntry={onToggleEntry}
          trailingAction={
            !showAllOptional && ungrantedOptionalEntries.length > 0 ? (
              <button
                type='button'
                className='inline-flex items-center rounded-md px-2 py-1 text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground'
                onClick={() => setShowAllOptional(true)}
              >
                Show {ungrantedOptionalEntries.length} more optional permission
                {ungrantedOptionalEntries.length === 1 ? '' : 's'}
              </button>
            ) : null
          }
        />
      ) : null}
    </div>
  );
}

function emptyGrantedPermissions(): SagaGrantedPermissionsView {
  return {
    capabilities: [],
    network: {
      whitelist: [],
      whitelistByNetwork: {},
    },
  };
}
