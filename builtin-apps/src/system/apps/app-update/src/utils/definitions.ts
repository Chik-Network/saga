import type {
  SagaAppCapabilityDefinitionView,
  UserBridgeCapability,
} from 'saga-system-app-sdk';

export function definitionMap(definitions: SagaAppCapabilityDefinitionView[]) {
  return new Map(definitions.map((d) => [d.key as UserBridgeCapability, d]));
}

export function isUserGrantable(
  definitions: Map<UserBridgeCapability, SagaAppCapabilityDefinitionView>,
  capability: UserBridgeCapability,
) {
  return definitions.get(capability)?.flags.userGrantable === true;
}
