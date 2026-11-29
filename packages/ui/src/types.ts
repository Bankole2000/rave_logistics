/** Health of a server or dependency as shown by StatusBadge (wave contract, Health). */
export type Status = 'ok' | 'unavailable' | 'unknown';

/** Default label for each status. */
export const statusLabels: Readonly<Record<Status, string>> = {
  ok: 'OK',
  unavailable: 'Unavailable',
  unknown: 'Unknown',
};

/** Visual weight of a UiButton. */
export type UiButtonVariant = 'primary' | 'secondary';
