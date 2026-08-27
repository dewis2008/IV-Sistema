import { formatMoneyEur } from './money';

export interface TaxYearRules {
  year: number;
  // GPM credit limits
  GPM_CREDIT_LIMIT_1: bigint; // €20,000.00
  GPM_CREDIT_LIMIT_2: bigint; // 2025: €35,000.00, 2026: €42,500.00

  // Progressive taxation (2026+)
  progressiveTaxation: boolean;
  VDU_36: bigint; // 83,237.40 € in 2026
  VDU_60: bigint; // 138,729.00 € in 2026

  // Standard GPM base rate when > credit limit (basis points)
  GPM_BASE_RATE_BP: bigint; // 2025: 1500n (15%), 2026: 2000n (20%)

  // Sodra base & contribution rates (basis points: 10000 = 100%)
  SODRA_BASE_PERCENT_BP: bigint; // 90.00%

  VSD_BP: bigint;               // 12.52%
  VSD_WITH_PENSION_BP: bigint;  // 15.52%
  PSD_BP: bigint;                // 6.98%

  // Minimums
  MMA: bigint;                  // 2025: 1_038.00 €, 2026: 1_153.00 €
  PSD_MONTHLY_MIN: bigint;      // 2025: 72.45 €, 2026: 80.48 €

  // 43 VDU max base
  SODRA_MAX_BASE: bigint;       // 2025: 88,188.30 €, 2026: 99,422.45 €
}

export const TAX_2025: TaxYearRules = {
  year: 2025,
  GPM_CREDIT_LIMIT_1: 20_000_00n, // €20,000.00
  GPM_CREDIT_LIMIT_2: 35_000_00n, // €35,000.00
  progressiveTaxation: false,
  VDU_36: 0n,
  VDU_60: 0n,
  GPM_BASE_RATE_BP: 1500n, // 15.00%
  SODRA_BASE_PERCENT_BP: 9000n, // 90.00%
  VSD_BP: 1252n,               // 12.52%
  VSD_WITH_PENSION_BP: 1552n,  // 15.52%
  PSD_BP: 698n,                // 6.98%
  MMA: 1_038_00n,              // 1 038.00 €
  PSD_MONTHLY_MIN: 72_45n,     // 72.45 € (6.98% * 1038 €)
  SODRA_MAX_BASE: 88_188_30n,  // 88 188.30 €
};

export const TAX_2026: TaxYearRules = {
  year: 2026,
  // GPM
  GPM_CREDIT_LIMIT_1: 20_000_00n, // €20,000.00
  GPM_CREDIT_LIMIT_2: 42_500_00n, // €42,500.00
  progressiveTaxation: true,
  // 2026 progressive GPM thresholds
  VDU_36: 83_237_40n,
  VDU_60: 138_729_00n,
  GPM_BASE_RATE_BP: 2000n, // 20.00%

  // Sodra
  SODRA_BASE_PERCENT_BP: 9000n, // 90.00%
  VSD_BP: 1252n,               // 12.52%
  VSD_WITH_PENSION_BP: 1552n,  // 15.52%
  PSD_BP: 698n,                // 6.98%

  // 2026
  MMA: 1_153_00n,
  PSD_MONTHLY_MIN: 80_48n,

  // 43 VDU
  SODRA_MAX_BASE: 99_422_45n,
};

export const TAX_RULES_BY_YEAR: Record<number, TaxYearRules> = {
  2025: TAX_2025,
  2026: TAX_2026,
};

export function getSupportedTaxYears(): number[] {
  return Object.keys(TAX_RULES_BY_YEAR).map(Number).sort((a, b) => a - b);
}

export function isTaxYearSupported(year?: number): boolean {
  if (year === undefined) return true;
  return year in TAX_RULES_BY_YEAR;
}

export class UnsupportedTaxYearError extends Error {
  constructor(public readonly year: number) {
    super(
      `Mokestiniai metai ${year} nėra palaikomi. Palaikomi metai: ${getSupportedTaxYears().join(', ')}.`
    );
    this.name = 'UnsupportedTaxYearError';
  }
}

export function getTaxRules(year?: number): TaxYearRules {
  if (year === undefined) {
    return TAX_2026;
  }
  const rules = TAX_RULES_BY_YEAR[year];
  if (!rules) {
    throw new UnsupportedTaxYearError(year);
  }
  return rules;
}

function mulDivRound(
  value: bigint,
  numerator: bigint,
  denominator: bigint
): bigint {
  return (value * numerator + denominator / 2n) / denominator;
}

function percentBp(value: bigint, basisPoints: bigint): bigint {
  return mulDivRound(value, basisPoints, 10_000n);
}

function calculateSodraBase(taxableProfit: bigint, rules: TaxYearRules = TAX_2026): bigint {
  const base = percentBp(
    taxableProfit,
    rules.SODRA_BASE_PERCENT_BP
  );

  return base > rules.SODRA_MAX_BASE
    ? rules.SODRA_MAX_BASE
    : base;
}

function calculateVsd(
  params: {
    taxableProfit: bigint;
    pensionAccumulation3Percent: boolean;
    vsdExempt: boolean;
  },
  rules: TaxYearRules = TAX_2026
): bigint {
  if (params.vsdExempt) {
    return 0n;
  }

  const base = calculateSodraBase(params.taxableProfit, rules);

  const rate = params.pensionAccumulation3Percent
    ? rules.VSD_WITH_PENSION_BP
    : rules.VSD_BP;

  return percentBp(base, rate);
}

function calculateAnnualPsdFromProfit(
  taxableProfit: bigint,
  rules: TaxYearRules = TAX_2026
): bigint {
  const base = calculateSodraBase(taxableProfit, rules);
  return percentBp(base, rules.PSD_BP);
}

function calculatePsd(
  params: {
    taxableProfit: bigint;
    minimumPsdMonths: number;
    psdFullyExempt?: boolean;
  },
  rules: TaxYearRules = TAX_2026
): bigint {
  if (params.psdFullyExempt) {
    return 0n;
  }

  const annualFromProfit =
    calculateAnnualPsdFromProfit(params.taxableProfit, rules);

  const minimum =
    rules.PSD_MONTHLY_MIN *
    BigInt(params.minimumPsdMonths);

  return annualFromProfit > minimum
    ? annualFromProfit
    : minimum;
}

function calculateGpmCreditRange(
  taxableProfit: bigint,
  rules: TaxYearRules = TAX_2026
): bigint {
  const limit1 = rules.GPM_CREDIT_LIMIT_1;
  const baseFivePercent = percentBp(taxableProfit, 500n);
  const extra = mulDivRound(
    taxableProfit * (taxableProfit - limit1),
    2n,
    30_000_000n
  );
  return baseFivePercent + extra;
}

export type GpmResult =
  | {
      amount: bigint;
      mode: 'credit';
      exact: true;
      creditAmount: bigint;
    }
  | {
      amount: bigint;
      mode: 'progressive';
      exact: true;
      creditAmount: bigint;
    }
  | {
      amount: null;
      mode: 'requires-other-income';
      exact: false;
      creditAmount: bigint;
    };

function calculateGpm(
  params: {
    taxableProfit: bigint;
    otherProgressiveIncomeCents?: bigint;
  },
  rules: TaxYearRules = TAX_2026
): GpmResult {
  const p = params.taxableProfit;

  if (p <= 0n) {
    return {
      amount: 0n,
      mode: 'credit',
      exact: true,
      creditAmount: 0n,
    };
  }

  const baseRateBp = rules.GPM_BASE_RATE_BP;

  if (p <= rules.GPM_CREDIT_LIMIT_1) {
    // 5% rate -> PMK = baseRate - 5%
    const baseGpm = percentBp(p, baseRateBp);
    const amount = percentBp(p, 500n);
    return {
      amount,
      mode: 'credit',
      exact: true,
      creditAmount: baseGpm - amount,
    };
  }

  if (p <= rules.GPM_CREDIT_LIMIT_2) {
    const amount = calculateGpmCreditRange(p, rules);
    const baseGpm = percentBp(p, baseRateBp);
    return {
      amount,
      mode: 'credit',
      exact: true,
      creditAmount: baseGpm > amount ? baseGpm - amount : 0n,
    };
  }

  // When taxable profit > rules.GPM_CREDIT_LIMIT_2
  if (!rules.progressiveTaxation) {
    // For non-progressive years (e.g. 2025): flat base rate applies (15%)
    const amount = percentBp(p, baseRateBp);
    return {
      amount,
      mode: 'credit',
      exact: true,
      creditAmount: 0n,
    };
  }

  // When IV taxable profit > rules.GPM_CREDIT_LIMIT_2 in progressive system (2026+)
  if (params.otherProgressiveIncomeCents === undefined) {
    return {
      amount: null,
      mode: 'requires-other-income',
      exact: false,
      creditAmount: 0n,
    };
  }

  const otherIncome = params.otherProgressiveIncomeCents;
  const ivExcess = p - rules.GPM_CREDIT_LIMIT_2;
  const totalProgressive = p + otherIncome;

  let gpmAmount = 0n;

  if (totalProgressive <= rules.VDU_36) {
    gpmAmount = percentBp(p, 2000n);
  } else if (totalProgressive <= rules.VDU_60) {
    const excessTier2 = totalProgressive - rules.VDU_36;
    let ivInTier2 = mulDivRound(excessTier2, ivExcess, totalProgressive);
    if (ivInTier2 < 0n) ivInTier2 = 0n;
    if (ivInTier2 > ivExcess) ivInTier2 = ivExcess;
    const ivInTier1 = p - ivInTier2;
    gpmAmount = percentBp(ivInTier1, 2000n) + percentBp(ivInTier2, 2500n);
  } else {
    const spanTier2 = rules.VDU_60 - rules.VDU_36;
    const excessTier3 = totalProgressive - rules.VDU_60;
    let ivInTier3 = mulDivRound(excessTier3, ivExcess, totalProgressive);
    let ivInTier2 = mulDivRound(spanTier2, ivExcess, totalProgressive);
    if (ivInTier3 < 0n) ivInTier3 = 0n;
    if (ivInTier3 > ivExcess) ivInTier3 = ivExcess;
    if (ivInTier2 < 0n) ivInTier2 = 0n;
    if (ivInTier2 + ivInTier3 > ivExcess) {
      ivInTier2 = ivExcess - ivInTier3;
    }
    const ivInTier1 = p - ivInTier2 - ivInTier3;
    gpmAmount = percentBp(ivInTier1, 2000n) + percentBp(ivInTier2, 2500n) + percentBp(ivInTier3, 3200n);
  }

  return {
    amount: gpmAmount,
    mode: 'progressive',
    exact: true,
    creditAmount: 0n,
  };
}

export interface IvTaxBreakdown {
  taxYear: number;
  expenseDeductionMethod: 'flat30' | 'actual';
  grossRevenueCents: number;
  deductionsCents: number;
  taxableProfitCents: number;
  sodraBaseCents: number;
  vsdCents: number;
  psdCents: number;
  gpmBaseCents: number;
  gpmCreditCents: number;
  gpmCents: number | null;
  totalTaxesCents: number | null;
  netIncomeCents: number | null;
  effectiveTaxRatePercent: number | null;
  formatted: {
    grossRevenue: string;
    deductions: string;
    taxableProfit: string;
    sodraBase: string;
    vsd: string;
    psd: string;
    gpmBase: string;
    gpmCredit: string;
    gpm: string;
    totalTaxes: string;
    netIncome: string;
    effectiveTaxRate: string;
  };
}

export interface TaxInputOptions {
  taxYear?: number;
  isHealthInsured?: boolean;
  minimumPsdMonths?: number;
  pensionAccumulation3Percent?: boolean;
  vsdExempt?: boolean;
  psdFullyExempt?: boolean;
  /**
   * Expense deduction method: 'flat30' (default) or 'actual'
   */
  expenseDeductionMethod?: 'flat30' | 'actual';
  /**
   * Actual expenses in cents when expenseDeductionMethod is 'actual'
   */
  actualExpensesCents?: number;
  /**
   * Other annual income that belongs to the 20 / 25 / 32 % GPM base, in cents.
   * Required when IV taxable profit exceeds €42,500 (in 2026+).
   */
  otherProgressiveIncomeCents?: number;
}

export function calculateIvTaxes(
  revenueCents: number,
  optionsOrIsHealthInsured?: boolean | TaxInputOptions,
  legacyMonthsWorked?: number
): IvTaxBreakdown {
  // Parse options for backwards compatibility
  let opts: TaxInputOptions = {};
  if (typeof optionsOrIsHealthInsured === 'boolean') {
    opts.isHealthInsured = optionsOrIsHealthInsured;
  } else if (optionsOrIsHealthInsured) {
    opts = optionsOrIsHealthInsured;
  }
  
  const rules = getTaxRules(opts.taxYear);
  const expenseMethod = opts.expenseDeductionMethod ?? 'flat30';
  const grossIncome = BigInt(Math.max(0, Math.round(revenueCents)));
  
  if (grossIncome <= 0n) {
    return {
      taxYear: rules.year,
      expenseDeductionMethod: expenseMethod,
      grossRevenueCents: 0,
      deductionsCents: 0,
      taxableProfitCents: 0,
      sodraBaseCents: 0,
      vsdCents: 0,
      psdCents: 0,
      gpmBaseCents: 0,
      gpmCreditCents: 0,
      gpmCents: 0,
      totalTaxesCents: 0,
      netIncomeCents: 0,
      effectiveTaxRatePercent: 0,
      formatted: {
        grossRevenue: formatMoneyEur(0),
        deductions: formatMoneyEur(0),
        taxableProfit: formatMoneyEur(0),
        sodraBase: formatMoneyEur(0),
        vsd: formatMoneyEur(0),
        psd: formatMoneyEur(0),
        gpmBase: formatMoneyEur(0),
        gpmCredit: formatMoneyEur(0),
        gpm: formatMoneyEur(0),
        totalTaxes: formatMoneyEur(0),
        netIncome: formatMoneyEur(0),
        effectiveTaxRate: '0,00 %',
      },
    };
  }

  const isHealthInsured = opts.isHealthInsured ?? true;
  const minimumPsdMonths = opts.minimumPsdMonths ?? (isHealthInsured ? 0 : (legacyMonthsWorked ?? 12));
  const pensionAccumulation3Percent = opts.pensionAccumulation3Percent ?? false;
  const vsdExempt = opts.vsdExempt ?? false;
  const psdFullyExempt = opts.psdFullyExempt ?? false;
  const otherProgressiveIncomeCents = opts.otherProgressiveIncomeCents === undefined || !Number.isFinite(opts.otherProgressiveIncomeCents)
    ? undefined
    : BigInt(Math.max(0, Math.round(opts.otherProgressiveIncomeCents)));

  const expenses = expenseMethod === 'actual'
    ? BigInt(Math.max(0, Math.round(opts.actualExpensesCents ?? 0)))
    : percentBp(grossIncome, 3000n);
  const taxableProfit = grossIncome > expenses ? grossIncome - expenses : 0n;
  const sodraBase = calculateSodraBase(taxableProfit, rules);

  const vsd = calculateVsd({
    taxableProfit,
    pensionAccumulation3Percent,
    vsdExempt,
  }, rules);

  const psd = calculatePsd({
    taxableProfit,
    minimumPsdMonths,
    psdFullyExempt,
  }, rules);

  const gpm = calculateGpm({
    taxableProfit,
    otherProgressiveIncomeCents,
  }, rules);
  
  const standardGpmBase = percentBp(taxableProfit, rules.GPM_BASE_RATE_BP);

  const knownTaxes = vsd + psd + (gpm.amount ?? 0n);
  const totalTaxes = gpm.amount !== null ? knownTaxes : null;
  const netIncome = gpm.amount !== null ? grossIncome - knownTaxes : null;
  
  let effectiveTaxRate = 0;
  if (totalTaxes !== null && grossIncome > 0n) {
    // scale by 10,000 for 2 decimal places (e.g. 15.79%)
    const rateBp = mulDivRound(totalTaxes, 10_000n, grossIncome);
    effectiveTaxRate = Number(rateBp) / 100;
  }

  const result: IvTaxBreakdown = {
    taxYear: rules.year,
    expenseDeductionMethod: expenseMethod,
    grossRevenueCents: Number(grossIncome),
    deductionsCents: Number(expenses),
    taxableProfitCents: Number(taxableProfit),
    sodraBaseCents: Number(sodraBase),
    vsdCents: Number(vsd),
    psdCents: Number(psd),
    gpmBaseCents: Number(standardGpmBase),
    gpmCreditCents: Number(gpm.creditAmount),
    gpmCents: gpm.amount !== null ? Number(gpm.amount) : null,
    totalTaxesCents: totalTaxes !== null ? Number(totalTaxes) : null,
    netIncomeCents: netIncome !== null ? Number(netIncome) : null,
    effectiveTaxRatePercent: totalTaxes !== null ? effectiveTaxRate : null,
    formatted: {
      grossRevenue: formatMoneyEur(Number(grossIncome)),
      deductions: formatMoneyEur(Number(expenses)),
      taxableProfit: formatMoneyEur(Number(taxableProfit)),
      sodraBase: formatMoneyEur(Number(sodraBase)),
      vsd: formatMoneyEur(Number(vsd)),
      psd: formatMoneyEur(Number(psd)),
      gpmBase: formatMoneyEur(Number(standardGpmBase)),
      gpmCredit: formatMoneyEur(Number(gpm.creditAmount)),
      gpm: gpm.amount !== null ? formatMoneyEur(Number(gpm.amount)) : 'N/A*',
      totalTaxes: totalTaxes !== null ? formatMoneyEur(Number(totalTaxes)) : 'N/A*',
      netIncome: netIncome !== null ? formatMoneyEur(Number(netIncome)) : 'N/A*',
      effectiveTaxRate: totalTaxes !== null ? `${effectiveTaxRate.toFixed(2).replace('.', ',')} %` : 'N/A*',
    },
  };
  
  return result;
}
