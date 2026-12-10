import type * as Generated from '../generated-types';

export const sagaThemeVars = {
  background: '--background',
  foreground: '--foreground',
  card: '--card',
  cardForeground: '--card-foreground',
  popover: '--popover',
  popoverForeground: '--popover-foreground',
  primary: '--primary',
  primaryForeground: '--primary-foreground',
  secondary: '--secondary',
  secondaryForeground: '--secondary-foreground',
  muted: '--muted',
  mutedForeground: '--muted-foreground',
  accent: '--accent',
  accentForeground: '--accent-foreground',
  destructive: '--destructive',
  destructiveForeground: '--destructive-foreground',
  border: '--border',
  input: '--input',
  ring: '--ring',
  radius: '--radius',
} as const;

export type SagaThemeVar = keyof typeof sagaThemeVars;

export function cssVar(name: SagaThemeVar): string {
  return `var(${sagaThemeVars[name]})`;
}

export function rawCssVar(name: SagaThemeVar): string {
  return `var(${sagaThemeVars[name]})`;
}

function normalizeCssVarValue(value: string): string {
  const trimmed = value.trim();

  const hslTuple =
    /^-?\d+(\.\d+)?(?:deg|rad|turn)?\s+-?\d+(\.\d+)?%\s+-?\d+(\.\d+)?%(?:\s*\/\s*(?:\d+(\.\d+)?%?|\.\d+))?$/;

  if (hslTuple.test(trimmed)) {
    return `hsl(${trimmed})`;
  }

  return trimmed;
}

export function applySagaThemeCssVars(
  theme: Generated.EnvironmentThemeView,
): void {
  let el = document.getElementById('saga-environment-theme-vars');

  if (!el) {
    el = document.createElement('style');
    el.id = 'saga-environment-theme-vars';
    document.head.appendChild(el);
  }

  const vars = Object.entries(theme.cssVars)
    .filter((entry): entry is [string, string] => {
      const [key, value] = entry;

      return (
        key.startsWith('--') &&
        typeof value === 'string' &&
        value.trim().length > 0
      );
    })
    .map(([key, value]) => `${key}: ${normalizeCssVarValue(value)};`)
    .join(' ');

  el.textContent = vars ? `:root { ${vars} }` : '';
}

export function clearSagaThemeCssVars(): void {
  document.getElementById('saga-environment-theme-vars')?.remove();
}
