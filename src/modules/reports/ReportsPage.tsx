import { useState, useEffect } from 'react';
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from 'recharts';
import { ReportSummary } from '@/bindings/api';
import { getReportSummary } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { Card, CardHeader, CardTitle, CardContent, CardDescription } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { DateInput, Input } from '@/components/ui/input';
import { Badge } from '@/components/ui/badge';
import { formatMoneyEur } from '@/lib/money';
import { calculateIvTaxes, getSupportedTaxYears, isTaxYearSupported } from '@/lib/taxes';
import { getCurrentYearRange, getCurrentMonthRange, getDateRangeError } from '@/lib/date';
import { useToast } from '@/components/ui/toast';
import { BarChart3, Calculator, Users, Clock, Wallet, AlertTriangle } from 'lucide-react';

export function ReportsPage() {
  const toast = useToast();
  const { activeSeller } = useSeller();

  const defaultRange = getCurrentYearRange();
  const [dateFrom, setDateFrom] = useState(defaultRange.dateFrom);
  const [dateTo, setDateTo] = useState(defaultRange.dateTo);
  const [summary, setSummary] = useState<ReportSummary | null>(null);
  const [otherProgressiveIncomeCents, setOtherProgressiveIncomeCents] = useState<number | undefined>();
  const dateRangeError = getDateRangeError(dateFrom, dateTo);

  const loadReports = async () => {
    if (dateRangeError) return;
    if (!activeSeller) {
      setSummary(null);
      return;
    }
    try {
      const data = await getReportSummary(activeSeller.id, dateFrom, dateTo);
      setSummary(data);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sugeneruoti ataskaitos');
    }
  };

  useEffect(() => {
    loadReports();
  }, [activeSeller, dateFrom, dateTo, dateRangeError]);

  // Formatuojame duomenis Recharts grafikui
  const chartData = (summary?.monthlyBreakdown || []).map((m) => ({
    month: m.month,
    'Išrašyta (€)': m.totalCents / 100,
    'Surinkta (€)': m.collectedCents / 100,
  }));

  const currentTaxYear = summary?.taxYear ?? (dateFrom ? parseInt(dateFrom.slice(0, 4), 10) : 2026);
  const isSupported = isTaxYearSupported(currentTaxYear);

  const taxYearTaxes = isSupported
    ? calculateIvTaxes(
        summary?.taxYearRevenueCents || 0,
        {
          taxYear: currentTaxYear,
          ...(activeSeller?.taxProfile ?? {
            minimumPsdMonths: activeSeller?.isHealthInsured ? 0 : 12,
            pensionAccumulation3Percent: false,
            vsdExempt: false,
          }),
          otherProgressiveIncomeCents,
        }
      )
    : null;
  const taxProfile = activeSeller?.taxProfile;
  const vsdRateLabel = taxProfile?.vsdExempt
    ? 'Netaikoma (pirmųjų metų lengvata)'
    : `${taxProfile?.pensionAccumulation3Percent ? '15.52' : '12.52'}% (nuo 90% pelno)`;
  const incomeRecognitionLabel = activeSeller?.incomeRecognition === 'accrual'
    ? 'kaupimo principą pagal paslaugos datą'
    : 'pinigų principą pagal mokėjimo datą';

  const setMonthFilter = () => {
    const range = getCurrentMonthRange();
    setDateFrom(range.dateFrom);
    setDateTo(range.dateTo);
  };

  const setYearFilter = () => {
    const range = getCurrentYearRange();
    setDateFrom(range.dateFrom);
    setDateTo(range.dateTo);
  };

  if (!activeSeller) {
    return (
      <div className="max-w-xl pt-12">
        <h1 className="text-xl font-semibold tracking-tight">Ataskaitoms reikia pardavėjo profilio</h1>
        <p className="mt-2 text-sm text-muted-foreground">
          Pridėkite pardavėją, kad programa galėtų apskaičiuoti pajamas, mokesčius ir gautinas sumas.
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-5">
      {/* Antraštė ir laikotarpio parinkiklis */}
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Ataskaitos</h1>
          <p className="text-xs text-muted-foreground">
            Pajamų dinamika, mokesčiai ir gautinos sumos
          </p>
        </div>

        <div className="flex items-center gap-2 bg-card p-1.5 rounded-lg border text-xs">
          <Button variant="ghost" size="sm" onClick={setMonthFilter} className="h-7 text-xs">
            Šis mėnuo
          </Button>
          <Button variant="ghost" size="sm" onClick={setYearFilter} className="h-7 text-xs">
            Šie metai
          </Button>
          <div className="h-4 w-px bg-border mx-1" />
          <div className="flex items-center gap-1.5">
            <span className="text-muted-foreground">Nuo:</span>
            <DateInput
              value={dateFrom}
              onChange={(e) => setDateFrom(e.target.value)}
              max={dateTo || undefined}
              aria-invalid={Boolean(dateRangeError)}
              className="h-7 w-32 text-[11px]"
            />
            <span className="text-muted-foreground">Iki:</span>
            <DateInput
              value={dateTo}
              onChange={(e) => setDateTo(e.target.value)}
              min={dateFrom || undefined}
              aria-invalid={Boolean(dateRangeError)}
              className="h-7 w-32 text-[11px]"
            />
          </div>
        </div>
      </div>
      {dateRangeError && <p role="alert" className="text-xs text-destructive">{dateRangeError}</p>}

      {/* Grafikas: Mėnesinė apyvarta ir pinigų srautai */}
      <Card>
        <CardHeader className="p-4 pb-2 border-b">
          <CardTitle className="text-sm font-semibold text-foreground flex items-center gap-2">
            <BarChart3 className="h-4 w-4 text-primary" />
            Mėnesinė apyvarta ir gautos įplaukos (EUR)
          </CardTitle>
        </CardHeader>
        <CardContent className="p-4">
          {chartData.length > 0 ? (
            <div className="h-72 w-full">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={chartData} margin={{ top: 10, right: 10, left: 10, bottom: 0 }}>
                  <CartesianGrid strokeDasharray="3 3" opacity={0.15} />
                  <XAxis dataKey="month" tick={{ fontSize: 11 }} />
                  <YAxis tick={{ fontSize: 11 }} tickFormatter={(val) => `${val} €`} />
                  <Tooltip
                    formatter={(value: any) => [`${Number(value).toFixed(2)} €`, '']}
                    contentStyle={{
                      fontSize: '12px',
                      borderRadius: '8px',
                      backgroundColor: 'hsl(var(--card))',
                      borderColor: 'hsl(var(--border))',
                    }}
                  />
                  <Legend wrapperStyle={{ fontSize: '11px', paddingTop: '10px' }} />
                  <Bar dataKey="Išrašyta (€)" fill="#3b82f6" radius={[4, 4, 0, 0]} />
                  <Bar dataKey="Surinkta (€)" fill="#10b981" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          ) : (
            <div className="h-48 flex items-center justify-center text-xs text-muted-foreground">
              Šiame laikotarpyje išrašytų sąskaitų nėra.
            </div>
          )}
        </CardContent>
      </Card>

      <div className="grid grid-cols-2 gap-4">
        {/* Mokesčių ir pajamų į rankas ataskaita */}
        <Card>
          <CardHeader className="p-4 pb-2 border-b flex flex-row items-center justify-between">
            <div>
              <CardTitle className="text-sm font-semibold text-foreground flex items-center gap-2">
                <Calculator className="h-4 w-4 text-primary" />
                Mokesčių ir pajamų į rankas ataskaita ({currentTaxYear} m.)
              </CardTitle>
              <CardDescription className="text-[11px] mt-0.5">
                Skaičiuojama nuo visų {currentTaxYear} m. pajamų, taikant {incomeRecognitionLabel}; pasirinktas laikotarpis taikomas tik pajamų grafikui ir „Top klientų“ ataskaitai.
              </CardDescription>
            </div>
            {taxYearTaxes && (
              <Badge variant="outline" className="shrink-0 whitespace-nowrap text-center font-mono text-xs">
                {taxYearTaxes.formatted.effectiveTaxRate}
              </Badge>
            )}
          </CardHeader>
          <CardContent className="p-0">
            {!isSupported ? (
              <div className="p-6 text-center text-xs space-y-2 text-amber-600 dark:text-amber-400">
                <AlertTriangle className="h-6 w-6 mx-auto text-amber-500" />
                <p className="font-semibold">Mokestiniai metai ({currentTaxYear} m.) nepalaikomi</p>
                <p className="text-muted-foreground text-[11px]">
                  Sistema palaiko {getSupportedTaxYears().join(', ')} metų mokesčių taisykles pagal LR teisės aktus.
                </p>
              </div>
            ) : taxYearTaxes && (
              <>
                {taxYearTaxes.grossRevenueCents === 0 && taxYearTaxes.psdCents > 0 && (
                  <div className="border-b bg-amber-500/10 px-4 py-3 text-xs text-amber-800 dark:text-amber-300">
                    Prognozėje įtraukta minimali PSD įmoka už {taxProfile?.minimumPsdMonths ?? (activeSeller.isHealthInsured ? 0 : 12)} mėn. Ją pakeiskite pardavėjo profilyje, jei esate draustas kitu pagrindu.
                  </div>
                )}
                {taxYearTaxes.taxableProfitCents > 42_500_00 && (
                  <div className="bg-muted/10 p-3 border-b flex flex-wrap items-center gap-2 text-xs">
                    <label htmlFor="report-other-progressive-income" className="font-semibold text-muted-foreground">
                      Kitos metinės progresinės pajamos (€):
                    </label>
                    <Input
                      id="report-other-progressive-income"
                      type="number"
                      min="0"
                      step="0.01"
                      value={otherProgressiveIncomeCents === undefined ? '' : otherProgressiveIncomeCents / 100}
                      onChange={(e) => setOtherProgressiveIncomeCents(
                        Number.isFinite(e.target.valueAsNumber)
                          ? Math.max(0, Math.round(e.target.valueAsNumber * 100))
                          : undefined
                      )}
                      aria-describedby="report-other-progressive-income-help"
                      className="h-7 w-32 text-right text-[11px]"
                    />
                    <span id="report-other-progressive-income-help" className="text-muted-foreground">
                      Nežinote? Palikite tuščią — GPM bus rodomas kaip N/A.
                    </span>
                  </div>
                )}
                <table className="w-full text-xs">
                  <thead className="bg-muted/40 border-b">
                    <tr>
                      <th className="p-2.5 text-left">Eilutė</th>
                      <th className="p-2.5 text-center">Tarifas / Pastaba</th>
                      <th className="p-2.5 text-right whitespace-nowrap">Suma (€)</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y font-mono">
                    <tr className="hover:bg-muted/20">
                      <td className="p-2.5 font-sans font-medium text-foreground">
                        {currentTaxYear} m. pajamos (Bruto)
                      </td>
                      <td className="p-2.5 text-center text-muted-foreground font-sans">
                        {incomeRecognitionLabel}
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap font-bold text-foreground">
                        {taxYearTaxes.formatted.grossRevenue}
                      </td>
                    </tr>

                    <tr className="hover:bg-muted/20 text-muted-foreground">
                      <td className="p-2.5 font-sans">
                        Leidžiami atskaitymai (-30%)
                      </td>
                      <td className="p-2.5 text-center font-sans">
                        30% be kvitų (prezumpciniai)
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap">
                        -{taxYearTaxes.formatted.deductions}
                      </td>
                    </tr>

                    <tr className="hover:bg-muted/20 bg-muted/10">
                      <td className="p-2.5 font-sans font-medium text-foreground">
                        Apmokestinamasis IV pelnas
                      </td>
                      <td className="p-2.5 text-center text-muted-foreground font-sans">
                        70% pajamų
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap font-semibold text-foreground">
                        {taxYearTaxes.formatted.taxableProfit}
                      </td>
                    </tr>

                    <tr className="hover:bg-muted/20">
                      <td className="p-2.5 font-sans">
                        VSD mokestis
                      </td>
                      <td className="p-2.5 text-center text-muted-foreground font-sans">
                        {vsdRateLabel}
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap text-destructive font-medium">
                        {taxYearTaxes.formatted.vsd}
                      </td>
                    </tr>

                    <tr className="hover:bg-muted/20">
                      <td className="p-2.5 font-sans">
                        PSD mokestis
                      </td>
                      <td className="p-2.5 text-center text-muted-foreground font-sans">
                        6.98% (nuo 90% pelno)
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap text-destructive font-medium">
                        {taxYearTaxes.formatted.psd}
                      </td>
                    </tr>

                    <tr className="hover:bg-muted/20">
                      <td className="p-2.5 font-sans">
                        GPM mokestis
                      </td>
                      <td className="p-2.5 text-center text-muted-foreground font-sans">
                        {taxYearTaxes.taxableProfitCents > 42_500_00
                          ? '20 / 25 / 32 % nuo bendros metinės pajamų bazės'
                          : `20 % bazinis tarifas − pajamų mokesčio kreditas (${taxYearTaxes.formatted.gpmCredit})`}
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap text-destructive font-medium">
                        {taxYearTaxes.formatted.gpm}
                      </td>
                    </tr>

                    {taxYearTaxes.totalTaxesCents === null && (
                      <tr className="bg-amber-500/10">
                        <td colSpan={3} className="p-2.5 font-sans text-center text-xs text-amber-700 dark:text-amber-400">
                          * Tiksliam GPM reikia kitų metinių progresinių pajamų sumos.
                        </td>
                      </tr>
                    )}

                    <tr className="hover:bg-muted/20 bg-destructive/5 font-semibold text-destructive">
                      <td className="p-2.5 font-sans">
                        Visi mokesčiai (VSD+PSD+GPM)
                      </td>
                      <td className="p-2.5 text-center font-sans text-xs">
                        Sodra + VMI
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap font-bold">
                        {taxYearTaxes.formatted.totalTaxes}
                      </td>
                    </tr>

                    <tr className="bg-emerald-500/10 dark:bg-emerald-950/20 text-emerald-700 dark:text-emerald-300 font-bold">
                      <td className="p-2.5 font-sans flex items-center gap-1.5">
                        <Wallet className="h-3.5 w-3.5" />
                        Lieka į rankas (Neto)
                      </td>
                      <td className="p-2.5 text-center font-sans text-xs">
                        Pajamos - Mokesčiai
                      </td>
                      <td className="p-2.5 text-right whitespace-nowrap text-emerald-600 dark:text-emerald-400 font-bold">
                        {taxYearTaxes.formatted.netIncome}
                      </td>
                    </tr>
                  </tbody>
                </table>
                <div className="p-2.5 border-t bg-muted/20 text-[10px] text-muted-foreground">
                  Pastaba: 30 % prezumpcinių išlaidų atskaitymo būdas taikomas, jei IV pajamos ar jų dalis nėra gaunamos iš darbdavio (GPMĮ 18 str.).
                </div>
              </>
            )}
          </CardContent>
        </Card>

        {/* Gautinų sumų senėjimas (Aging report) */}
        <Card>
          <CardHeader className="p-4 pb-2 border-b">
            <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
              <Clock className="h-4 w-4 text-amber-500" />
              Gautinų sumų senėjimo analizė (Aging)
            </CardTitle>
          </CardHeader>
          <CardContent className="p-3.5 space-y-2.5 text-xs">
            <div className="flex justify-between items-center p-2 rounded bg-muted/20">
              <span className="text-muted-foreground">Einamasis (0-30 d. iki termino):</span>
              <span className="font-mono font-semibold">
                {formatMoneyEur(summary?.aging.currentCents || 0)}
              </span>
            </div>
            <div className="flex justify-between items-center p-2 rounded bg-muted/20">
              <span className="text-muted-foreground">Pradelsta 1-30 d.:</span>
              <span className="font-mono font-semibold text-amber-600">
                {formatMoneyEur(summary?.aging.overdue30Cents || 0)}
              </span>
            </div>
            <div className="flex justify-between items-center p-2 rounded bg-muted/20">
              <span className="text-muted-foreground">Pradelsta 31-60 d.:</span>
              <span className="font-mono font-semibold text-orange-600">
                {formatMoneyEur(summary?.aging.overdue60Cents || 0)}
              </span>
            </div>
            <div className="flex justify-between items-center p-2 rounded bg-muted/20">
              <span className="text-muted-foreground">Pradelsta 61+ d.:</span>
              <span className="font-mono font-bold text-destructive">
                {formatMoneyEur(summary?.aging.overdue90PlusCents || 0)}
              </span>
            </div>
            <div className="flex justify-between items-center p-2.5 rounded-lg border bg-muted/50 font-bold">
              <span>Bendra gautina suma:</span>
              <span className="font-mono text-primary text-sm">
                {formatMoneyEur(summary?.aging.totalOutstandingCents || 0)}
              </span>
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Top klientai */}
      <Card>
        <CardHeader className="p-4 pb-2 border-b">
          <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
            <Users className="h-4 w-4 text-primary" />
            Top 10 didžiausių klientų pagal pajamas
          </CardTitle>
        </CardHeader>
        <CardContent className="p-0">
          {summary?.topClients && summary.topClients.length > 0 ? (
            <table className="w-full text-xs">
              <thead className="bg-muted/40 border-b">
                <tr>
                  <th className="p-2.5 text-left w-8">#</th>
                  <th className="p-2.5 text-left">Pirkėjas</th>
                  <th className="p-2.5 text-center w-24">Sąskaitų vnt.</th>
                  <th className="p-2.5 text-right w-36">Išrašyta suma</th>
                  <th className="p-2.5 text-right w-40">Apmokėta suma (iš išrašytų)</th>
                </tr>
              </thead>
              <tbody className="divide-y font-mono">
                {summary.topClients.map((c, idx) => (
                  <tr key={c.clientId} className="hover:bg-muted/20">
                    <td className="p-2.5 text-muted-foreground text-center">{idx + 1}</td>
                    <td className="p-2.5 font-sans font-semibold text-foreground">{c.clientName}</td>
                    <td className="p-2.5 text-center font-sans">{c.invoiceCount}</td>
                    <td className="p-2.5 text-right font-bold">{formatMoneyEur(c.totalCents)}</td>
                    <td className="p-2.5 text-right text-emerald-600 font-semibold">
                      {formatMoneyEur(c.paidCents)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <div className="p-6 text-center text-xs text-muted-foreground">
              Klientų pajamų šiame intervale nėra.
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
