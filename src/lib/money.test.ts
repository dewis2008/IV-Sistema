import { describe, it, expect } from 'vitest';
import {
  calculateLine,
  calculateDocumentTotals,
  formatMoneyEur,
  formatQuantity,
  parseMoneyCents,
  parseQuantityMicros,
  amountInWordsLt,
} from './money';
import testVectors from '../../tests/fixtures/money-vectors.json';

describe('Money arithmetic matching Rust domain', () => {
  it('passes all golden test vectors', () => {
    for (const vector of testVectors) {
      const result = calculateLine(
        vector.quantityMicros,
        vector.unitPriceCents,
        vector.taxRateBasisPoints
      );

      expect(result.subtotalCents).toBe(vector.expectedSubtotalCents);
      expect(result.taxCents).toBe(vector.expectedTaxCents);
      expect(result.totalCents).toBe(vector.expectedTotalCents);
    }
  });

  it('formats money to Lithuanian EUR strings correctly', () => {
    expect(formatMoneyEur(10050)).toBe('100,50 €');
    expect(formatMoneyEur(123456789)).toBe('1 234 567,89 €');
    expect(formatMoneyEur(0)).toBe('0,00 €');
    expect(formatMoneyEur(-500)).toBe('-5,00 €');
  });

  it('formats quantity from micros correctly', () => {
    expect(formatQuantity(1000000)).toBe('1');
    expect(formatQuantity(2500000)).toBe('2.5');
    expect(formatQuantity(123456)).toBe('0.123456');
    expect(formatQuantity(10000000)).toBe('10');
  });

  it('parses string inputs without loss of precision', () => {
    expect(parseMoneyCents('100.50')).toBe(10050);
    expect(parseMoneyCents('100,50')).toBe(10050);
    expect(parseMoneyCents('1 234,56')).toBe(123456);
    expect(parseMoneyCents('5')).toBe(500);

    expect(parseQuantityMicros('1')).toBe(1000000);
    expect(parseQuantityMicros('1.5')).toBe(1500000);
    expect(parseQuantityMicros('0,123456')).toBe(123456);
  });

  it('converts amounts to Lithuanian words', () => {
    expect(amountInWordsLt(0)).toBe('Nulis eurų 00 ct');
    expect(amountInWordsLt(100)).toBe('Vienas euras 00 ct');
    expect(amountInWordsLt(200)).toBe('Du eurai 00 ct');
    expect(amountInWordsLt(1000)).toBe('Dešimt eurų 00 ct');
    expect(amountInWordsLt(2100)).toBe('Dvidešimt vienas euras 00 ct');
    expect(amountInWordsLt(12550)).toBe('Šimtas dvidešimt penki eurai 50 ct');
  });

  it('calculates document totals correctly', () => {
    const lines = [
      { subtotalCents: 1000, taxCents: 210 },
      { subtotalCents: 3083, taxCents: 647 },
    ];
    const totals = calculateDocumentTotals(lines);
    expect(totals.subtotalCents).toBe(4083);
    expect(totals.taxCents).toBe(857);
    expect(totals.totalCents).toBe(4940);
  });
});
