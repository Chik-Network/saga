import { PermissionEditor, type RequestedPermissionsView } from 'saga-app-ui';
import type {
  RustBridgeApprovalRequest,
  SagaGrantedPermissionsView,
  SagaNetworkWhitelistEntry,
} from 'saga-system-app-sdk';

interface Props {
  approval: Extract<RustBridgeApprovalRequest, { kind: 'permissionGrants' }>;
}

export function PermissionGrantsApprovalCard({ approval }: Props) {
  const capabilities = approval.capabilities.map((item) => item.capability);
  const capabilityDefinitions = approval.capabilities.map(
    (item) => item.definition,
  );
  const sharedNetworkWhitelist: SagaNetworkWhitelistEntry[] = [];
  const networkWhitelistByNetwork: Record<string, SagaNetworkWhitelistEntry[]> =
    {};

  for (const target of approval.networkWhitelist) {
    if (target.networkId) {
      (networkWhitelistByNetwork[target.networkId] ??= []).push(target.entry);
    } else {
      sharedNetworkWhitelist.push(target.entry);
    }
  }

  const requestedPermissions: RequestedPermissionsView = {
    capabilities: {
      required: capabilities,
      optional: [],
    },
    network: {
      whitelist: {
        required: sharedNetworkWhitelist,
        optional: [],
      },
      whitelistByNetwork: Object.fromEntries(
        Object.entries(networkWhitelistByNetwork).map(
          ([networkId, entries]) => [
            networkId,
            { required: entries, optional: [] },
          ],
        ),
      ),
    },
  };

  const grantedPermissions: SagaGrantedPermissionsView = {
    capabilities,
    network: {
      whitelist: sharedNetworkWhitelist,
      whitelistByNetwork: networkWhitelistByNetwork,
    },
  };

  return (
    <PermissionEditor
      requestedPermissions={requestedPermissions}
      grantedPermissions={grantedPermissions}
      capabilityDefinitions={capabilityDefinitions}
      editable={false}
      emptyText='No additional permissions requested.'
      requiredSectionTitle='Additional permissions'
    />
  );
}
