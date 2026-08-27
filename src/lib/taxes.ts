import { formatMoneyEur } from './money';

export const DEDUCTION_RATE = 0.30; // 30% leidžiami atskaitymai
export const TAXABLE_PROFIT_RATE = 0.70; // 70% apmokestinamasis pelnas
export const SODRA_BASE_RATE = 0.90; // 90% pelno yra Sodros bazė
export const VSD_RATE = 0.1252; // 12.52% VSD tarifas
export const PSD_RATE = 0.0698; // 6.98% PSD tarifas
export const GPM_BASE_RATE = 0.15; // 15% bazinis GPM tarifas

export const GPM_TIER_1_LIMIT_EUR = 20_000; // Iki 20 000 € pelno efektyvus tarifas 5%
export const GPM_TIER_2_LIMIT_EUR = 35_000; // 20 000 - 35 000 € pelno kreditas tolygiai mažėja iki 0

export interface IvTaxBreakdown {
  grossRevenueCents: number;
  deductionsCents: number;
  taxableProfitCents: number;
  sodraBaseCents: number;
  vsdCents: number;
  psdCents: number;
  gpmBaseCents: number;
  gpmCreditCents: number;
  gpmCents: number;
  totalTaxesCents: number;
  netIncomeCents: number;
  effectiveTaxRatePercent: number;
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

/**
 * Apskaičiuoja 2026 m. Lietuvos Individualios veiklos pagal pažymą mokesčius:
 * - 30% prezumpciniai leidžiami atskaitymai
 * - Apmokestinamasis IV pelnas: 70% pajamų
 * - VSD: 12.52% nuo 90% pelno
 * - PSD: 6.98% nuo 90% pelno. Jei !isHealthInsured, taikomas minimumas (80,48 € / mėn).
 * - GPM (2026 m. taisyklės):
 *   - Pelnas <= 20 000 €: GPM 5%
 *   - Pelnas 20 000 - 42 500 €: efektyvus tarifas auga nuo 5% iki 20%
 *   - Pelnas > 42 500 €: taikomos progresinės 20 / 25 / 32 % pakopos.
 */
export function calculateIvTaxes(
  revenueCents: number,
  isHealthInsured: boolean = true,
  monthsWorked: number = 12
): IvTaxBreakdown {
  if (revenueCents <= 0) {
    return {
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
        effectiveTaxRate: '0.00 %',
      },
    };
  }

  const grossRevenueCents = Math.round(revenueCents);

  // 1. 30% leidžiami atskaitymai
  const deductionsCents = Math.round(grossRevenueCents * DEDUCTION_RATE);

  // 2. Apmokestinamasis IV pelnas (70%)
  const taxableProfitCents = grossRevenueCents - deductionsCents;
  const profitEur = taxableProfitCents / 100;

  // 3. Sodra bazė (90% pelno)
  const sodraBaseCents = Math.round(taxableProfitCents * SODRA_BASE_RATE);
  const sodraBaseEur = sodraBaseCents / 100;

  // 4. VSD (12.52% nuo Sodra bazės)
  const vsdCents = Math.round(sodraBaseEur * VSD_RATE * 100);

  // 5. PSD (6.98% nuo Sodra bazės)
  let psdCents = Math.round(sodraBaseEur * PSD_RATE * 100);
  if (!isHealthInsured) {
    const psdMinCents = Math.round(80.48 * monthsWorked * 100);
    if (psdCents < psdMinCents) {
      psdCents = psdMinCents;
    }
  }

  // 6. GPM pagal 2026 m. taisykles
  let gpmCents = 0;
  if (profitEur <= 20_000) {
    gpmCents = Math.round(profitEur * 0.05 * 100);
  } else if (profitEur <= 42_500) {
    const credit = profitEur * (0.15 - (2 / 300_000) * (profitEur - 20_000));
    gpmCents = Math.max(0, Math.round((profitEur * 0.20 - credit) * 100));
  } else {
    const VDU36 = 83_237.40;
    const VDU60 = 138_729.00;

    let gpmEur = 0;
    if (profitEur <= VDU36) {
      gpmEur = profitEur * 0.20;
    } else if (profitEur <= VDU60) {
      gpmEur = VDU36 * 0.20 + (profitEur - VDU36) * 0.25;
    } else {
      gpmEur = VDU36 * 0.20 + (VDU60 - VDU36) * 0.25 + (profitEur - VDU60) * 0.32;
    }
    gpmCents = Math.round(gpmEur * 100);
  }

  // Tiesiog dėl atgalinio suderinamumo (nes formuluotės pasikeitė, GPM bazė nebe 15%)
  const gpmBaseCents = gpmCents;
  const gpmCreditCents = 0;

  // 7. Visi mokesčiai
  const totalTaxesCents = vsdCents + psdCents + gpmCents;

  // 8. Lieka į rankas
  const netIncomeCents = grossRevenueCents - totalTaxesCents;

  // 9. Efektyvus mokesčių tarifas procentais (15.785% -> 15.79%)
  const effectiveTaxRatePercent = Math.round((totalTaxesCents / grossRevenueCents) * 100 * 100) / 100;

  return {
    grossRevenueCents,
    deductionsCents,
    taxableProfitCents,
    sodraBaseCents,
    vsdCents,
    psdCents,
    gpmBaseCents,
    gpmCreditCents,
    gpmCents,
    totalTaxesCents,
    netIncomeCents,
    effectiveTaxRatePercent,
    formatted: {
      grossRevenue: formatMoneyEur(grossRevenueCents),
      deductions: formatMoneyEur(deductionsCents),
      taxableProfit: formatMoneyEur(taxableProfitCents),
      sodraBase: formatMoneyEur(sodraBaseCents),
      vsd: formatMoneyEur(vsdCents),
      psd: formatMoneyEur(psdCents),
      gpmBase: formatMoneyEur(gpmBaseCents),
      gpmCredit: formatMoneyEur(gpmCreditCents),
      gpm: formatMoneyEur(gpmCents),
      totalTaxes: formatMoneyEur(totalTaxesCents),
      netIncome: formatMoneyEur(netIncomeCents),
      effectiveTaxRate: `${effectiveTaxRatePercent.toFixed(2).replace('.', ',')} %`,
    },
  };
}
