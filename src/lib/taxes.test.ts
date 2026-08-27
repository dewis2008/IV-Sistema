import { describe, it, expect } from 'vitest';
import { calculateIvTaxes } from './taxes';

describe('Lithuanian 2026 IV Tax Calculations', () => {
  it('matches the exact example for 42 000 € gross revenue', () => {
    const revenueCents = 42_000_00; // 42 000.00 €
    const result = calculateIvTaxes(revenueCents, true, 12);

    expect(result.grossRevenueCents).toBe(42_000_00);
    expect(result.deductionsCents).toBe(12_600_00);
    expect(result.taxableProfitCents).toBe(29_400_00);
    expect(result.sodraBaseCents).toBe(26_460_00);
    expect(result.vsdCents).toBe(3312_79); // 3 312.79 €
    expect(result.psdCents).toBe(1846_91); // 1 846.91 €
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
    // Galutinis = 700 € (5% nuo 14 000 €)
    expect(res.gpmCents).toBe(700_00);
  });

  it('calculates Tier 3 (> 42 500 € profit) GPM accurately (progressive)', () => {
    // 100 000 € revenue -> 70 000 € profit (> 42 500 €)
    const res = calculateIvTaxes(100_000_00);
    expect(res.taxableProfitCents).toBe(70_000_00);
    // Since 70,000 <= 83,237.40, rate is 20% flat.
    // 70_000 * 0.20 = 14_000
    expect(res.gpmCents).toBe(14_000_00);
  });

  it('calculates PSD minimum correctly if !isHealthInsured', () => {
    // 1000 € revenue -> 700 profit -> 630 sodra base -> PSD = 630 * 0.0698 = 43.97 €
    // But minimum is 80.48 * 12 = 965.76 €
    const res = calculateIvTaxes(1_000_00, false, 12);
    expect(res.psdCents).toBe(965_76);
  });
});
