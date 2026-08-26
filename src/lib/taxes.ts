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
 * - PSD: 6.98% nuo 90% pelno
 * - GPM (su 2026 m. pajamų mokesčio kreditu):
 *   - Bazinis GPM = 15% pelno
 *   - Jei pelnas <= 20 000 €: Kreditas = pelnas * 0.10 (efektyvus GPM 5%)
 *   - Jei pelnas 20 000 - 35 000 €: Kreditas = pelnas * (0.10 - (0.10 / 15000) * (pelnas - 20000))
 *   - Jei pelnas > 35 000 €: Kreditas = 0 (efektyvus GPM 15%)
 *   - Galutinis GPM = Bazinis GPM - Kreditas
 * - Visi mokesčiai = VSD + PSD + GPM
 * - Lieka į rankas = Metinės pajamos - Visi mokesčiai
 *
 * @param revenueCents Bendros metinės pajamos centais
 */
export function calculateIvTaxes(revenueCents: number): IvTaxBreakdown {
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
  const psdCents = Math.round(sodraBaseEur * PSD_RATE * 100);

  // 6. GPM (Bazinis 15% - Kreditas pagal 2026 m. formulę)
  const gpmBaseCents = Math.round(profitEur * GPM_BASE_RATE * 100);

  let gpmCreditCents = 0;
  if (profitEur <= GPM_TIER_1_LIMIT_EUR) {
    // Pelnas <= 20 000 €: Kreditas = pelnas * 0.10 (efektyvus tarifas 5%)
    gpmCreditCents = Math.round(profitEur * 0.10 * 100);
  } else if (profitEur <= GPM_TIER_2_LIMIT_EUR) {
    // Pelnas > 20 000 € ir <= 35 000 €
    const creditRate = 0.10 - (0.10 / 15000) * (profitEur - 20000);
    gpmCreditCents = Math.round(profitEur * creditRate * 100);
  } else {
    // Pelnas > 35 000 €: Kreditas = 0
    gpmCreditCents = 0;
  }

  // Galutinis GPM
  const gpmCents = Math.max(0, gpmBaseCents - gpmCreditCents);

  // 7. Visi mokesčiai
  const totalTaxesCents = vsdCents + psdCents + gpmCents;

  // 8. Lieka į rankas
  const netIncomeCents = grossRevenueCents - totalTaxesCents;

  // 9. Efektyvus mokesčių tarifas procentais
  const effectiveTaxRatePercent = (totalTaxesCents / grossRevenueCents) * 100;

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
    effectiveTaxRatePercent: Number(effectiveTaxRatePercent.toFixed(2)),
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
      effectiveTaxRate: `${effectiveTaxRatePercent.toFixed(2)} %`,
    },
  };
}
