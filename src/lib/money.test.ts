import { describe, it, expect } from 'vitest';
import {
  calculateLine,
  calculateDocumentTotals,
  formatMoneyEur,
  formatQuantity,
  parseMoneyCents,
  parseQuantityMicros,
  parseTimeQuantityMicros,
  formatTimeQuantity,
  amountInWordsLt,
} from './money';

describe('Money arithmetic matching IV domain', () => {
  it('calculates line total correctly', () => {
    // 1 vnt. * 100.50 €
    const res1 = calculateLine(1000000, 10050);
    expect(res1.subtotalCents).toBe(10050);
    expect(res1.totalCents).toBe(10050);

    // 2.5 vnt. * 10.00 € = 25.00 €
    const res2 = calculateLine(2500000, 1000);
    expect(res2.subtotalCents).toBe(2500);
    expect(res2.totalCents).toBe(2500);

    // 3.333333 vnt. * 10.00 € = 33.33 €
    const res3 = calculateLine(3333333, 1000);
    expect(res3.totalCents).toBe(3333);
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

  it('rejects precision that cannot be represented', () => {
    expect(() => parseMoneyCents('12,999')).toThrow('Suma gali turėti tik 2 skaitmenis po kablelio');
    expect(() => parseQuantityMicros('1,1234567')).toThrow('Kiekis gali turėti ne daugiau kaip 6 skaitmenis po kablelio');
    expect(() => parseMoneyCents('12abc')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseQuantityMicros('1,2abc')).toThrow('Neteisinga trupmeninė dalis');
  });

  it('rejects inputs without any digits or malformed symbols', () => {
    expect(() => parseMoneyCents('-')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseMoneyCents('.')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseMoneyCents(',')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseMoneyCents('-.')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseMoneyCents('-,')).toThrow('Neteisingas sumos skaičius');
    expect(() => parseMoneyCents('abc')).toThrow('Neteisingas sumos skaičius');

    expect(() => parseQuantityMicros('-')).toThrow('Neteisingas kiekis');
    expect(() => parseQuantityMicros('.')).toThrow('Neteisingas kiekis');
    expect(() => parseQuantityMicros(',')).toThrow('Neteisingas kiekis');
    expect(() => parseQuantityMicros('-.')).toThrow('Neteisingas kiekis');
    expect(() => parseQuantityMicros('-,')).toThrow('Neteisingas kiekis');
    expect(() => parseQuantityMicros('abc')).toThrow('Neteisingas kiekis');
  });

  it('parses and formats time quantities in HH:MM', () => {
    // 10 val. 44 min. × 20 €/val. = 214,67 €
    const duration = parseTimeQuantityMicros('10:44');
    expect(duration).toBe(10_733_333);
    expect(calculateLine(duration, 2000).totalCents).toBe(21467);
    expect(formatTimeQuantity(duration)).toBe('10:44');
    expect(formatTimeQuantity(1_500_000)).toBe('1:30');
    expect(formatTimeQuantity(parseTimeQuantityMicros('12:00'))).toBe('12:00');
  });

  it('rejects ambiguous time quantities', () => {
    expect(() => parseTimeQuantityMicros('12.5')).toThrow('Laiką įveskite formatu HH:MM');
    expect(() => parseTimeQuantityMicros('12:5')).toThrow('Laiką įveskite formatu HH:MM');
    expect(() => parseTimeQuantityMicros('12:60')).toThrow('Minutės negali viršyti 59');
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
      { totalCents: 1000 },
      { totalCents: 3083 },
    ];
    const totals = calculateDocumentTotals(lines);
    expect(totals.subtotalCents).toBe(4083);
    expect(totals.totalCents).toBe(4083);
  });
});
