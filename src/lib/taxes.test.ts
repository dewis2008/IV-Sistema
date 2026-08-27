import { describe, it, expect } from 'vitest';
import {
  calculateIvTaxes,
  getTaxRules,
  TAX_2025,
  TAX_2026,
  TAX_RULES_BY_YEAR,
  isTaxYearSupported,
  getSupportedTaxYears,
  UnsupportedTaxYearError,
} from './taxes';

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
    // 28 571.43 € revenue -> exactly 20 000.00 € profit after rounded 30% expenses.
    const res = calculateIvTaxes(28_571_43);
    expect(res.taxableProfitCents).toBe(20_000_00);
    expect(res.gpmBaseCents).toBe(4_000_00);
    expect(res.gpmCreditCents).toBe(3_000_00);
    expect(res.gpmCents).toBe(1_000_00);
  });

  it('tapers the GPM credit to zero at 42 500 € profit', () => {
    // 60 714.28 € revenue -> exactly 42 500.00 € profit.
    const atLimit = calculateIvTaxes(60_714_28);
    expect(atLimit.taxableProfitCents).toBe(42_500_00);
    expect(atLimit.gpmBaseCents).toBe(8_500_00);
    expect(atLimit.gpmCreditCents).toBe(0);
    expect(atLimit.gpmCents).toBe(8_500_00);

    // 60 714.30 € revenue -> 42 500.01 € profit and no credit remains.
    const aboveLimit = calculateIvTaxes(60_714_30, {
      otherProgressiveIncomeCents: 0,
    });
    expect(aboveLimit.taxableProfitCents).toBe(42_500_01);
    expect(aboveLimit.gpmCreditCents).toBe(0);
    expect(aboveLimit.gpmCents).toBe(8_500_00);
  });

  it('calculates Tier 3 (> 42 500 € profit) GPM accurately (progressive)', () => {
    // 100 000 € revenue -> 70 000 € profit (> 42 500 €)
    const res = calculateIvTaxes(100_000_00, {
      otherProgressiveIncomeCents: 0,
    });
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

  it('applies the PSD minimum with zero revenue when uninsured', () => {
    const res = calculateIvTaxes(0, {
      isHealthInsured: false,
      minimumPsdMonths: 12,
    });

    expect(res.psdCents).toBe(965_76);
    expect(res.totalTaxesCents).toBe(965_76);
    expect(res.netIncomeCents).toBe(-965_76);
  });

  it('uses the pension accumulation VSD rate and honours VSD/PSD exemptions', () => {
    const normal = calculateIvTaxes(42_000_00, { psdFullyExempt: true });
    const withPension = calculateIvTaxes(42_000_00, {
      pensionAccumulation3Percent: true,
      psdFullyExempt: true,
    });
    const vsdExempt = calculateIvTaxes(42_000_00, {
      vsdExempt: true,
    });
    const psdExempt = calculateIvTaxes(42_000_00, { psdFullyExempt: true });

    expect(normal.vsdCents).toBe(3312_79);
    expect(withPension.vsdCents).toBe(4106_59);
    expect(vsdExempt.vsdCents).toBe(0);
    expect(vsdExempt.psdCents).toBe(1846_91);
    expect(psdExempt.psdCents).toBe(0);
  });

  it('calculates proportional GPM on IV when taxable profit > 42 500 € with other progressive income (VMI case)', () => {
    // VMI official case:
    // IV taxable profit = 45 000.00 €, other income = 60 000.00 € (total 105 000.00 €).
    // Result: 44 481.84 € at 20% + 518.16 € at 25% = 9 025.91 € GPM on IV (902591 cents).
    // 64 285.71 € revenue -> 30% expenses (19 285.71 €) -> 45 000.00 € profit.
    const res = calculateIvTaxes(64_285_71, {
      otherProgressiveIncomeCents: 60_000_00,
    });

    expect(res.taxableProfitCents).toBe(45_000_00);
    expect(res.gpmCents).toBe(9025_91);
  });

  it('taxes entire IV profit at 20% when profit > 42 500 € but total income <= 36 VDU', () => {
    // 71 428.57 € revenue -> 50 000.00 € profit.
    // other income = 20 000.00 € -> total progressive = 70 000.00 € <= 83 237.40 € (36 VDU).
    // All 50 000.00 € taxed at 20% = 10 000.00 € GPM.
    const res = calculateIvTaxes(71_428_57, {
      otherProgressiveIncomeCents: 20_000_00,
    });

    expect(res.taxableProfitCents).toBe(50_000_00);
    expect(res.gpmCents).toBe(10_000_00);
  });

  it('calculates GPM for tier 3 when total income > 60 VDU', () => {
    // 114 285.71 € revenue -> 80 000.00 € profit.
    // other income = 80 000.00 € -> total progressive = 160 000.00 € (> 138 729.00 €).
    // ivExcess = 37 500.00 €.
    // ivInTier3 = 4 985.39 € (32%), ivInTier2 = 13 005.84 € (25%), ivInTier1 = 62 008.77 € (20%).
    // GPM = 17 248.53 € (1724853 cents).
    const res = calculateIvTaxes(114_285_71, {
      otherProgressiveIncomeCents: 80_000_00,
    });

    expect(res.taxableProfitCents).toBe(80_000_00);
    expect(res.gpmCents).toBe(17248_53);
  });

  it('switches progressive GPM rates exactly at 36 and 60 VDU with zero other income', () => {
    // The revenue values below yield the stated profit exactly after 30% expenses.
    const at36Vdu = calculateIvTaxes(118_910_57, {
      otherProgressiveIncomeCents: 0,
    });
    const above36Vdu = calculateIvTaxes(118_912_00, {
      otherProgressiveIncomeCents: 0,
    });
    expect(at36Vdu.taxableProfitCents).toBe(83_237_40);
    expect(at36Vdu.gpmCents).toBe(16_647_48);
    expect(above36Vdu.taxableProfitCents).toBe(83_238_40);
    expect(above36Vdu.gpmCents).toBe(16_647_70);

    const at60Vdu = calculateIvTaxes(198_184_28, {
      otherProgressiveIncomeCents: 0,
    });
    const above60Vdu = calculateIvTaxes(198_185_71, {
      otherProgressiveIncomeCents: 0,
    });
    expect(at60Vdu.taxableProfitCents).toBe(138_729_00);
    expect(at60Vdu.gpmCents).toBe(29_670_38);
    expect(above60Vdu.taxableProfitCents).toBe(138_730_00);
    expect(above60Vdu.gpmCents).toBe(29_670_67);
  });

  it('caps the Sodra base at 43 VDU', () => {
    // 90% of 110 469.39 € is exactly the 99 422.45 € cap.
    const atCap = calculateIvTaxes(157_813_41);
    const aboveCap = calculateIvTaxes(171_428_57);

    expect(atCap.taxableProfitCents).toBe(110_469_39);
    expect(atCap.sodraBaseCents).toBe(99_422_45);
    expect(aboveCap.taxableProfitCents).toBe(120_000_00);
    expect(aboveCap.sodraBaseCents).toBe(99_422_45);
    expect(aboveCap.vsdCents).toBe(atCap.vsdCents);
    expect(aboveCap.psdCents).toBe(atCap.psdCents);
  });

  it('includes other progressive income when calculating proportional IV GPM', () => {
    // 100 000 € revenue -> 70 000 € profit
    // other income = 20 000 € -> total progressive = 90 000 €
    // ivExcess = 27 500 €
    // excessTier2 = 6 762.60 €
    // ivInTier2 = 2 066.35 € at 25% = 516.59 €
    // ivInTier1 = 67 933.65 € at 20% = 13 586.73 €
    // GPM = 14 103.32 € (1410332 cents)
    const res = calculateIvTaxes(100_000_00, {
      otherProgressiveIncomeCents: 20_000_00,
    });

    expect(res.gpmCents).toBe(14_103_32);
  });

  it('marks GPM as indeterminate when other progressive income is unknown for profit > 42 500 €', () => {
    const res = calculateIvTaxes(100_000_00);

    expect(res.gpmCents).toBeNull();
    expect(res.totalTaxesCents).toBeNull();
    expect(res.netIncomeCents).toBeNull();
  });

  it('supports multi-year tax rules with getTaxRules and throws on unsupported years', () => {
    expect(TAX_RULES_BY_YEAR[2026]).toBe(TAX_2026);
    expect(TAX_RULES_BY_YEAR[2025]).toBe(TAX_2025);
    expect(getTaxRules(2026)).toBe(TAX_2026);
    expect(getTaxRules(2025)).toBe(TAX_2025);
    expect(getTaxRules()).toBe(TAX_2026);

    expect(isTaxYearSupported(2025)).toBe(true);
    expect(isTaxYearSupported(2026)).toBe(true);
    expect(isTaxYearSupported(2027)).toBe(false);
    expect(getSupportedTaxYears()).toEqual([2025, 2026]);

    expect(() => getTaxRules(2027)).toThrow(UnsupportedTaxYearError);
    expect(() => calculateIvTaxes(42_000_00, { taxYear: 2027 })).toThrow(UnsupportedTaxYearError);
  });

  it('calculates 2025 tax rules accurately (35 000 € PMK limit, 15% flat above limit, 2025 PSD minimum)', () => {
    // 2025: Profit 20 000 € (revenue 28 571.43 €) -> 5% GPM = 1 000.00 € (100000 cents)
    const res20k = calculateIvTaxes(28_571_43, { taxYear: 2025 });
    expect(res20k.taxYear).toBe(2025);
    expect(res20k.taxableProfitCents).toBe(20_000_00);
    expect(res20k.gpmCents).toBe(1_000_00);
    expect(res20k.gpmCreditCents).toBe(2_000_00);

    // 2025: Profit 30 000 € (revenue 42 857.14 €) -> GPM = 3 500.00 €
    const res30k = calculateIvTaxes(42_857_14, { taxYear: 2025 });
    expect(res30k.taxableProfitCents).toBe(30_000_00);
    expect(res30k.gpmCents).toBe(3_500_00);
    expect(res30k.gpmCreditCents).toBe(1_000_00);

    // 2025: Profit 35 000 € (revenue 50 000.00 €) -> GPM = 5 250.00 € (15%), PMK = 0
    const res35k = calculateIvTaxes(50_000_00, { taxYear: 2025 });
    expect(res35k.taxableProfitCents).toBe(35_000_00);
    expect(res35k.gpmCents).toBe(5_250_00);
    expect(res35k.gpmCreditCents).toBe(0);

    // 2025: Profit 50 000 € (revenue 71 428.57 €) -> flat 15% GPM = 7 500.00 € without needing other progressive income
    const res50k = calculateIvTaxes(71_428_57, { taxYear: 2025 });
    expect(res50k.taxableProfitCents).toBe(50_000_00);
    expect(res50k.gpmCents).toBe(7_500_00);
    expect(res50k.totalTaxesCents).not.toBeNull();

    // 2025 PSD minimum: 72.45 € * 12 = 869.40 € (86940 cents)
    const resPsdMin = calculateIvTaxes(1_000_00, { taxYear: 2025, isHealthInsured: false, minimumPsdMonths: 12 });
    expect(resPsdMin.psdCents).toBe(869_40);
  });

  it('supports actual expenses deduction method option', () => {
    const res = calculateIvTaxes(100_000_00, {
      expenseDeductionMethod: 'actual',
      actualExpensesCents: 40_000_00,
      otherProgressiveIncomeCents: 0,
    });

    expect(res.expenseDeductionMethod).toBe('actual');
    expect(res.grossRevenueCents).toBe(100_000_00);
    expect(res.deductionsCents).toBe(40_000_00);
    expect(res.sodraProfitCents).toBe(60_000_00);
    expect(res.sodraBaseCents).toBe(54_000_00);
    expect(res.vsdCents).toBe(6_760_80);
    expect(res.psdCents).toBe(3_769_20);
    expect(res.taxableProfitCents).toBe(49_470_00);
    expect(res.gpmCents).toBe(9_894_00);
  });

  it('does not let actual-expense GPM profit fall below zero after the PSD minimum', () => {
    const res = calculateIvTaxes(100_000_00, {
      expenseDeductionMethod: 'actual',
      actualExpensesCents: 99_500_00,
      isHealthInsured: false,
      minimumPsdMonths: 12,
    });

    expect(res.sodraProfitCents).toBe(500_00);
    expect(res.sodraBaseCents).toBe(450_00);
    expect(res.vsdCents).toBe(56_34);
    expect(res.psdCents).toBe(965_76);
    expect(res.taxableProfitCents).toBe(0);
    expect(res.gpmCents).toBe(0);
  });
});
