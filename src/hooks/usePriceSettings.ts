import { useLocalStorage } from 'usehooks-ts';

/** Currencies that CoinGecko quotes XCH in. */
export const FIAT_CURRENCIES = [
  'USD',
  'EUR',
  'GBP',
  'JPY',
  'CNY',
  'CAD',
  'AUD',
  'CHF',
  'KRW',
  'INR',
  'BRL',
  'MXN',
] as const;

export type FiatCurrency = (typeof FIAT_CURRENCIES)[number];

/**
 * Chik is not listed by CoinGecko and Dexie quotes no native ticker, so there is nothing to look
 * up. The setting stays visible so the UI keeps its shape, but it is inactive until a source
 * exists; both the settings page and the fetch loop read this flag.
 */
export const PRICE_LOOKUPS_AVAILABLE = false;

export function usePriceSettings() {
  const [storedCurrency, setCurrency] = useLocalStorage<FiatCurrency>(
    'saga-fiat-currency',
    'USD',
  );
  const [pricesEnabled, setPricesEnabled] = useLocalStorage<boolean>(
    'saga-price-lookups',
    true,
  );

  // Fall back to USD if the stored value isn't a supported currency.
  const currency = FIAT_CURRENCIES.includes(storedCurrency)
    ? storedCurrency
    : 'USD';

  return { currency, setCurrency, pricesEnabled, setPricesEnabled };
}
