import { AssetKind } from '@/bindings';
import chikNative from '@/images/chik-native.svg';
import { Coins, FilePenLine, Image, UndoDot, User } from 'lucide-react';

export interface AssetIconProps {
  asset: {
    icon_url: string | null;
    kind: AssetKind;
    revocation_address: string | null;
    ticker?: string | null;
  };
  size?: 'sm' | 'md' | 'lg';
  className?: string;
}

const sizeClasses = {
  sm: 'max-w-6 max-h-6',
  md: 'max-w-8 max-h-8',
  lg: 'max-w-10 max-h-10',
};

// The asset service serves the Chia icon for the native coin, so it is drawn from the bundled
// Chik mark instead of `icon_url`.
const NATIVE_TICKERS = new Set(['XCK', 'XCH']);

export function AssetIcon({
  asset,
  size = 'sm',
  className = '',
}: AssetIconProps) {
  const sizeClass = sizeClasses[size];
  const imgClasses = `${sizeClass} rounded object-cover`;

  if (NATIVE_TICKERS.has((asset.ticker ?? '').toUpperCase())) {
    return (
      <img
        src={chikNative}
        className={`${imgClasses} ${className}`}
        alt='Chik'
        loading='lazy'
        aria-hidden='true'
      />
    );
  }

  if (asset.icon_url) {
    return (
      <img
        src={asset.icon_url}
        className={`${imgClasses} ${className}`}
        alt='Asset icon'
        loading='lazy'
        aria-hidden='true'
      />
    );
  }

  const iconClasses = `${sizeClass} rounded stroke-1`;
  return asset.kind === 'token' ? (
    asset.revocation_address ? (
      <UndoDot className={`${iconClasses} ${className}`} aria-hidden='true' />
    ) : (
      <Coins className={`${iconClasses} ${className}`} aria-hidden='true' />
    )
  ) : asset.kind === 'nft' ? (
    <Image className={`${iconClasses} ${className}`} aria-hidden='true' />
  ) : asset.kind === 'option' ? (
    <FilePenLine className={`${iconClasses} ${className}`} aria-hidden='true' />
  ) : (
    <User className={`${iconClasses} ${className}`} aria-hidden='true' />
  );
}
