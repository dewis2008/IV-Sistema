import { describe, expect, it } from 'vitest';
import { formatLocalDate, getDateRangeError } from './date';

describe('formatLocalDate', () => {
  it('keeps the locally selected calendar day', () => {
    expect(formatLocalDate(new Date(2026, 7, 28))).toBe('2026-08-28');
  });
});

describe('getDateRangeError', () => {
  it('rejects an end date before the start date', () => {
    expect(getDateRangeError('2026-08-28', '2026-08-27')).toBe(
      'Pabaigos data negali būti ankstesnė už pradžios datą.'
    );
  });

  it('allows matching, valid order, and incomplete filters', () => {
    expect(getDateRangeError('2026-08-28', '2026-08-28')).toBeNull();
    expect(getDateRangeError('2026-08-27', '2026-08-28')).toBeNull();
    expect(getDateRangeError('', '2026-08-28')).toBeNull();
  });
});
