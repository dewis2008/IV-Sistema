import { describe, it, expect } from 'vitest';
import { calculateIvTaxes } from './taxes';

describe('Lithuanian 2026 IV Tax Calculations', () => {
  it('matches the exact example for 42 000 € gross revenue', () => {
    const revenueCents = 42_000_00; // 42 000.00 €
    const result = calculateIvTaxes(revenueCents);

    expect(result.grossRevenueCents).toBe(42_000_00);
    expect(result.deductionsCents).toBe(12_600_00);
    expect(result.taxableProfitCents).toBe(29_400_00);
    expect(result.sodraBaseCents).toBe(26_460_00);
    expect(result.vsdCents).toBe(3312_79); // 3 312.79 €
    expect(result.psdCents).toBe(1846_91); // 1 846.91 €
    expect(result.gpmBaseCents).toBe(4410_00); // 4 410.00 €
    expect(result.gpmCreditCents).toBe(1097_60); // 1 097.60 €
    expect(result.gpmCents).toBe(3312_40); // 3 312.40 €
    expect(result.totalTaxesCents).toBe(8472_10); // 8 472.10 €
    expect(result.netIncomeCents).toBe(33527_90); // 33 527.90 €
    expect(result.effectiveTaxRatePercent).toBe(20.17);
  });

  it('handles zero or negative revenue gracefully', () => {
    const resZero = calculateIvTaxes(0);
    expect(resZero.totalTaxesCents).toBe(0);
    expect(resZero.netIncomeCents).toBe(0);

    const resNeg = calculateIvTaxes(-5000);
    expect(resNeg.totalTaxesCents).toBe(0);
    expect(resNeg.netIncomeCents).toBe(0);
  });

  it('calculates Tier 1 (<= 20 000 € profit) GPM accurately', () => {
    // 20 000 € revenue -> 14 000 € profit
    const res = calculateIvTaxes(20_000_00);
    expect(res.taxableProfitCents).toBe(14_000_00);
    // Kreditas = 14 000 * 0.10 = 1 400 €
    expect(res.gpmCreditCents).toBe(1400_00);
    // Bazinis = 14 000 * 0.15 = 2 100 €
    expect(res.gpmBaseCents).toBe(2100_00);
    // Galutinis = 700 € (5% nuo 14 000 €)
    expect(res.gpmCents).toBe(700_00);
  });

  it('calculates Tier 3 (> 35 000 € profit) GPM accurately', () => {
    // 60 000 € revenue -> 42 000 € profit (> 35 000 €)
    const res = calculateIvTaxes(60_000_00);
    expect(res.taxableProfitCents).toBe(42_000_00);
    expect(res.gpmCreditCents).toBe(0);
    expect(res.gpmBaseCents).toBe(6300_00);
    expect(res.gpmCents).toBe(6300_00); // 15% nuo 42 000 €
  });
});
