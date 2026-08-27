import { useState, useEffect } from 'react';
import { DashboardSummary, TaxProfile } from '@/bindings/api';
import { getDashboardSummary, getInvoiceDetail, saveSeller } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { Card, CardHeader, CardTitle, CardContent, CardDescription } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { formatMoneyEur } from '@/lib/money';
import { calculateIvTaxes, getSupportedTaxYears, isTaxYearSupported } from '@/lib/taxes';
import {
  TrendingUp,
  Clock,
  AlertCircle,
  Plus,
  FileText,
  Users,
  Shield,
  ArrowUpRight,
  Calculator,
  Wallet,
  AlertTriangle,
} from 'lucide-react';
import { useToast } from '@/components/ui/toast';
import { InvoiceDetailModal } from '@/modules/invoices/InvoiceDetailModal';
import { InvoiceEditorModal } from '@/modules/invoices/InvoiceEditorModal';

interface DashboardPageProps {
  onNewInvoice: () => void;
  onNavigate: (tab: any) => void;
}

export function DashboardPage({ onNewInvoice, onNavigate }: DashboardPageProps) {
  const toast = useToast();
  const { activeSeller, refreshSellers } = useSeller();

  const [summary, setSummary] = useState<DashboardSummary | null>(null);

  const [selectedDetail, setSelectedDetail] = useState<any>(null);
  const [isDetailOpen, setIsDetailOpen] = useState(false);
  const [isEditorOpen, setIsEditorOpen] = useState(false);

  const [otherProgressiveIncomeCents, setOtherProgressiveIncomeCents] = useState<number | undefined>();

  const loadDashboard = async () => {
    try {
      const data = await getDashboardSummary(activeSeller?.id || null);
      setSummary(data);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko užkrauti suvestinės');
    }
  };

  useEffect(() => {
    loadDashboard();
  }, [activeSeller]);

  const handleInvoiceClick = async (id: string) => {
    try {
      const detail = await getInvoiceDetail(id);
      setSelectedDetail(detail);
      if (detail.invoice.status === 'draft') {
        setIsEditorOpen(true);
      } else {
        setIsDetailOpen(true);
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko atidaryti sąskaitos');
    }
  };

  const totalRevenue = summary?.totalRevenueCents || 0;
  const currentTaxYear = summary?.taxYear;
  const taxYearLabel = currentTaxYear === undefined ? '—' : `${currentTaxYear} m.`;
  const taxYearRevenue = summary?.taxYearRevenueCents || 0;
  const isSupportedTaxYear = currentTaxYear !== undefined && isTaxYearSupported(currentTaxYear);
  const taxProfile = activeSeller?.taxProfile ?? {
    minimumPsdMonths: activeSeller?.isHealthInsured ? 0 : 12,
    pensionAccumulation3Percent: false,
    vsdExempt: false,
  };
  const updateTaxProfile = async (nextTaxProfile: TaxProfile) => {
    if (!activeSeller) return;
    try {
      await saveSeller({ ...activeSeller, taxProfile: nextTaxProfile });
      await refreshSellers();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išsaugoti mokesčių nustatymų');
    }
  };
  const taxBreakdown = currentTaxYear !== undefined && isSupportedTaxYear
    ? calculateIvTaxes(taxYearRevenue, {
        ...taxProfile,
        taxYear: currentTaxYear,
        otherProgressiveIncomeCents,
      })
    : null;
  const vsdRateLabel = taxProfile.vsdExempt
    ? 'Netaikoma (pirmųjų metų lengvata)'
    : `${taxProfile.pensionAccumulation3Percent ? '15.52' : '12.52'}% nuo 90% pelno`;
  const incomeRecognitionLabel = activeSeller?.incomeRecognition === 'accrual'
    ? 'Kaupimo principas pagal paslaugos datą'
    : 'Pinigų principas pagal mokėjimo datą';

  return (
    <div className="space-y-5">
      {/* Pasveikinimas ir greiti veiksmai */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Finansinė Suvestinė</h1>
          <p className="text-xs text-muted-foreground">
            {activeSeller ? `${activeSeller.name} individualios veiklos apžvalga` : 'Pasirinkite arba sukurkite pardavėjo profilį'}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <Button size="sm" onClick={onNewInvoice}>
            <Plus className="h-3.5 w-3.5 mr-1.5" />
            Nauja sąskaita
          </Button>
        </div>
      </div>

      {/* KPI kortelių tinklelis */}
      <div className="grid grid-cols-4 gap-3.5">
        {/* Pajamos (Apyvarta) */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Bendra apyvarta (Bruto)
            </CardTitle>
            <TrendingUp className="h-4 w-4 text-primary" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-foreground">
              {formatMoneyEur(totalRevenue)}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              Šį mėnesį: {formatMoneyEur(summary?.currentMonthRevenueCents || 0)}
            </p>
          </CardContent>
        </Card>

        {/* Grynosios pajamos į rankas */}
        <Card className="border-emerald-500/30 bg-emerald-500/5 dark:bg-emerald-950/10">
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-semibold text-emerald-700 dark:text-emerald-400 flex items-center gap-1.5">
              <Wallet className="h-4 w-4 text-emerald-600 dark:text-emerald-400" />
              Lieka į rankas (Neto)
            </CardTitle>
            <Badge variant="success" className="text-[10px] px-1.5 py-0">
              {taxBreakdown ? `${taxBreakdown.effectiveTaxRatePercent}% mokesčių` : 'N/A'}
            </Badge>
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-emerald-600 dark:text-emerald-400">
              {taxBreakdown?.formatted.netIncome ?? 'N/A'}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              Pajamos atskaičius visus mokesčius
            </p>
          </CardContent>
        </Card>

        {/* Visi mokesčiai */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Numatomi mokesčiai ({taxYearLabel})
            </CardTitle>
            <Calculator className="h-4 w-4 text-amber-500" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-foreground">
              {taxBreakdown?.formatted.totalTaxes ?? 'N/A'}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              {taxBreakdown
                ? `VSD: ${taxBreakdown.formatted.vsd} | PSD: ${taxBreakdown.formatted.psd} | GPM: ${taxBreakdown.formatted.gpm}`
                : 'Mokesčių taisyklės šiems metams neparengtos'}
            </p>
          </CardContent>
        </Card>

        {/* Neapmokėtas likutis / Pradelsta */}
        <Card className={summary?.overdueCount ? 'border-destructive/40 bg-destructive/5' : ''}>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Gautinas likutis
            </CardTitle>
            {summary?.overdueCount ? (
              <AlertCircle className="h-4 w-4 text-destructive" />
            ) : (
              <Clock className="h-4 w-4 text-muted-foreground" />
            )}
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-foreground">
              {formatMoneyEur(summary?.outstandingCents || 0)}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              {summary?.overdueCount ? (
                <span className="text-destructive font-medium">
                  {summary.overdueCount} pradelstos ({formatMoneyEur(summary.overdueCents)})
                </span>
              ) : (
                `Surinkta įplaukų: ${formatMoneyEur(summary?.collectedMonthCents || 0)}`
              )}
            </p>
          </CardContent>
        </Card>
      </div>

      {/* Prominent "Į rankas" / mokestinių metų mokesčių skaičiuoklės widget */}
      <Card className="border-primary/20 shadow-xs">
        <CardHeader className="p-4 pb-2 border-b flex flex-row items-center justify-between">
          <div>
            <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
              <Calculator className="h-4 w-4 text-primary" />
              {taxYearLabel} Individualios veiklos mokesčių ir pajamų „į rankas“ suvestinė
            </CardTitle>
            <CardDescription className="text-xs mt-0.5">
              {incomeRecognitionLabel}. Taikoma individualiai veiklai pagal pažymą su 30% prezumpciniais leidžiamais atskaitymais.
            </CardDescription>
          </div>
          <div className="text-right">
            <span className="text-[11px] text-muted-foreground mr-2">Efektyvus tarifas:</span>
            <Badge variant="outline" className="font-mono font-bold">
              {taxBreakdown?.formatted.effectiveTaxRate ?? 'N/A'}
            </Badge>
          </div>
        </CardHeader>
        <CardContent className="p-0">
          {currentTaxYear === undefined ? (
            <div className="p-6 text-center text-xs text-muted-foreground">
              Įkeliama mokestinių metų informacija…
            </div>
          ) : !isSupportedTaxYear ? (
            <div className="p-6 text-center text-xs space-y-2 text-amber-600 dark:text-amber-400">
              <AlertTriangle className="h-6 w-6 mx-auto text-amber-500" />
              <p className="font-semibold">Mokestiniai metai ({currentTaxYear} m.) nepalaikomi</p>
              <p className="text-muted-foreground text-[11px]">
                Sistema palaiko {getSupportedTaxYears().join(', ')} metų mokesčių taisykles pagal LR teisės aktus.
              </p>
            </div>
          ) : taxBreakdown && (
            <>
          <div className="bg-muted/10 p-3 border-b flex items-center gap-4 text-xs overflow-x-auto">
            <div className="flex items-center gap-2 whitespace-nowrap">
              <span className="font-semibold text-muted-foreground">Nedraustų mėnesių sk. (min PSD):</span>
              <input
                type="number"
                min="0"
                max="12"
                key={`${activeSeller?.id}-${taxProfile.minimumPsdMonths}`}
                defaultValue={taxProfile.minimumPsdMonths}
                onBlur={(e) => void updateTaxProfile({
                  ...taxProfile,
                  minimumPsdMonths: Math.min(12, Math.max(0, Number(e.target.value) || 0)),
                })}
                className="w-14 h-6 px-1 border rounded text-center bg-background"
              />
            </div>
            <label className="flex items-center gap-1.5 cursor-pointer whitespace-nowrap">
              <input
                type="checkbox"
                checked={taxProfile.pensionAccumulation3Percent}
                onChange={(e) => void updateTaxProfile({ ...taxProfile, pensionAccumulation3Percent: e.target.checked })}
                className="rounded border-input"
              />
              <span className="text-muted-foreground">Papildomai kaupiu pensijai (3 %)</span>
            </label>
            <label className="flex items-center gap-1.5 cursor-pointer whitespace-nowrap">
              <input
                type="checkbox"
                checked={taxProfile.vsdExempt}
                onChange={(e) => void updateTaxProfile({ ...taxProfile, vsdExempt: e.target.checked })}
                className="rounded border-input"
              />
              <span className="text-muted-foreground">VSD pirmųjų metų lengvata</span>
            </label>
            {taxBreakdown.taxableProfitCents > 42_500_00 && currentTaxYear >= 2026 && (
              <label className="flex items-center gap-1.5 whitespace-nowrap">
                <span className="font-semibold text-muted-foreground">Kitos metinės progresinės pajamos (€):</span>
                <input
                  type="number"
                  min="0"
                  step="0.01"
                  value={otherProgressiveIncomeCents === undefined ? '' : otherProgressiveIncomeCents / 100}
                  onChange={(e) => setOtherProgressiveIncomeCents(
                    Number.isFinite(e.target.valueAsNumber)
                      ? Math.max(0, Math.round(e.target.valueAsNumber * 100))
                      : undefined
                  )}
                  aria-describedby="other-progressive-income-help"
                  className="w-28 h-6 px-1 border rounded text-right bg-background"
                />
                <span id="other-progressive-income-help" className="text-muted-foreground">
                  Nežinote? Palikite tuščią.
                </span>
              </label>
            )}
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead className="bg-muted/40 border-b">
                <tr>
                  <th className="p-2.5 text-left font-semibold">Rodiklis</th>
                  <th className="p-2.5 text-center font-semibold">Tarifas / Formulė</th>
                  <th className="p-2.5 text-right font-semibold">Suma (€)</th>
                </tr>
              </thead>
              <tbody className="divide-y font-mono">
                <tr className="hover:bg-muted/20">
                  <td className="p-2.5 font-sans font-medium text-foreground">
                    Metinės pajamos (Gross apyvarta)
                  </td>
                  <td className="p-2.5 text-center text-muted-foreground font-sans">
                    {incomeRecognitionLabel}
                  </td>
                  <td className="p-2.5 text-right font-bold text-foreground">
                    {taxBreakdown.formatted.grossRevenue}
                  </td>
                </tr>

                <tr className="hover:bg-muted/20 text-muted-foreground">
                  <td className="p-2.5 font-sans">
                    Leidžiami atskaitymai (sąnaudos)
                  </td>
                  <td className="p-2.5 text-center font-sans">
                    30% nuo pajamų (be dokumentų)
                  </td>
                  <td className="p-2.5 text-right">
                    -{taxBreakdown.formatted.deductions}
                  </td>
                </tr>

                <tr className="hover:bg-muted/20 bg-muted/10">
                  <td className="p-2.5 font-sans font-medium text-foreground">
                    Apmokestinamasis IV pelnas
                  </td>
                  <td className="p-2.5 text-center text-muted-foreground font-sans">
                    70% nuo pajamų
                  </td>
                  <td className="p-2.5 text-right font-semibold text-foreground">
                    {taxBreakdown.formatted.taxableProfit}
                  </td>
                </tr>

                <tr className="hover:bg-muted/20">
                  <td className="p-2.5 font-sans">
                    VSD (Valstybinis socialinis draudimas)
                  </td>
                  <td className="p-2.5 text-center text-muted-foreground font-sans">
                    {vsdRateLabel}
                  </td>
                  <td className="p-2.5 text-right text-destructive font-medium">
                    {taxBreakdown.formatted.vsd}
                  </td>
                </tr>

                <tr className="hover:bg-muted/20">
                  <td className="p-2.5 font-sans">
                    PSD (Privalomasis sveikatos draudimas)
                  </td>
                  <td className="p-2.5 text-center text-muted-foreground font-sans">
                    6.98% nuo 90% pelno
                  </td>
                  <td className="p-2.5 text-right text-destructive font-medium">
                    {taxBreakdown.formatted.psd}
                  </td>
                </tr>

                <tr className="hover:bg-muted/20">
                  <td className="p-2.5 font-sans">
                    GPM (Gyventojų pajamų mokestis)
                  </td>
                  <td className="p-2.5 text-center text-muted-foreground font-sans">
                    {currentTaxYear >= 2026
                      ? (taxBreakdown.taxableProfitCents > 42_500_00
                          ? '20 / 25 / 32 % nuo bendros metinės pajamų bazės'
                          : `20 % bazinis tarifas − pajamų mokesčio kreditas (${taxBreakdown.formatted.gpmCredit})`)
                      : (taxBreakdown.taxableProfitCents > 35_000_00
                          ? '15 % bazinis tarifas'
                          : `15 % bazinis tarifas − pajamų mokesčio kreditas (${taxBreakdown.formatted.gpmCredit})`)}
                  </td>
                  <td className="p-2.5 text-right text-destructive font-medium">
                    {taxBreakdown.formatted.gpm}
                  </td>
                </tr>

                {taxBreakdown.totalTaxesCents === null && (
                  <tr className="hover:bg-muted/20 bg-amber-500/10">
                    <td colSpan={3} className="p-2.5 font-sans text-amber-700 dark:text-amber-400 text-center text-xs">
                      * Įveskite kitas metines progresines pajamas — be jų tikslaus GPM apskaičiuoti negalima (taikomi 20 / 25 / 32 % tarifai).
                    </td>
                  </tr>
                )}

                <tr className="hover:bg-muted/20 bg-destructive/5 font-semibold text-destructive">
                  <td className="p-2.5 font-sans">
                    Visi mokesčiai (VSD + PSD + GPM)
                  </td>
                  <td className="p-2.5 text-center font-sans text-xs">
                    Sodra + VMI
                  </td>
                  <td className="p-2.5 text-right font-bold">
                    {taxBreakdown.formatted.totalTaxes}
                  </td>
                </tr>

                <tr className="bg-emerald-500/10 dark:bg-emerald-950/20 text-emerald-700 dark:text-emerald-300 font-bold text-sm">
                  <td className="p-3 font-sans flex items-center gap-2">
                    <Wallet className="h-4 w-4" />
                    LIEKA Į RANKAS (Grynosios pajamos)
                  </td>
                  <td className="p-3 text-center font-sans text-xs">
                    Pajamos - Mokesčiai
                  </td>
                  <td className="p-3 text-right text-base text-emerald-600 dark:text-emerald-400">
                    {taxBreakdown.formatted.netIncome}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
          <div className="p-2.5 border-t bg-muted/20 text-[10px] text-muted-foreground">
            Pastaba: 30 % prezumpcinių išlaidų atskaitymo būdas taikomas, jei IV pajamos ar jų dalis nėra gaunamos iš darbdavio (GPMĮ 18 str.).
          </div>
            </>
          )}
        </CardContent>
      </Card>

      {/* Paskutinių sąskaitų sąrašas ir greitos nuorodos */}
      <div className="grid grid-cols-3 gap-4">
        {/* Paskutinės sąskaitos */}
        <Card className="col-span-2">
          <CardHeader className="p-3.5 flex flex-row items-center justify-between border-b">
            <div>
              <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground">
                Paskutiniai išrašyti dokumentai
              </CardTitle>
            </div>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => onNavigate('invoices')}
              className="text-xs text-primary h-7"
            >
              Visos sąskaitos
              <ArrowUpRight className="h-3.5 w-3.5 ml-1" />
            </Button>
          </CardHeader>
          <CardContent className="p-0">
            {summary?.recentInvoices && summary.recentInvoices.length > 0 ? (
              <div className="divide-y text-xs">
                {summary.recentInvoices.slice(0, 6).map((inv) => (
                  <div
                    key={inv.id}
                    onClick={() => handleInvoiceClick(inv.id)}
                    className="flex items-center justify-between p-3 hover:bg-muted/40 cursor-pointer transition-colors"
                  >
                    <div className="flex items-center gap-2.5">
                      <div className="h-7 w-7 rounded bg-muted/60 flex items-center justify-center font-mono text-[11px] font-bold text-primary">
                        SF
                      </div>
                      <div>
                        <div className="font-bold text-foreground font-mono">
                          {inv.fullNumber || '(Juodraštis)'}
                        </div>
                        <div className="text-[11px] text-muted-foreground">
                          {inv.issueDate}
                        </div>
                      </div>
                    </div>

                    <div className="flex items-center gap-3">
                      <div className="text-right">
                        <div className="font-mono font-bold text-foreground">
                          {formatMoneyEur(inv.totalCents)}
                        </div>
                        <div className="text-[10px] text-muted-foreground">
                          Terminas: {inv.dueDate}
                        </div>
                      </div>

                      <Badge
                        variant={
                          inv.paymentStatus === 'paid'
                            ? 'success'
                            : inv.paymentStatus === 'overdue'
                            ? 'destructive'
                            : inv.paymentStatus === 'credited'
                            ? 'muted'
                            : 'outline'
                        }
                      >
                        {inv.paymentStatus === 'paid'
                          ? 'Apmokėta'
                          : inv.paymentStatus === 'overdue'
                          ? 'Pradelsta'
                          : inv.paymentStatus === 'credited'
                          ? 'Kredituota'
                          : 'Neapmokėta'}
                      </Badge>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="p-6 text-center text-xs text-muted-foreground">
                Dokumentų dar nėra. Sukurkite pirmąją sąskaitą faktūrą!
              </div>
            )}
          </CardContent>
        </Card>

        {/* Greiti veiksmai ir statusas */}
        <div className="space-y-3.5">
          <Card>
            <CardHeader className="p-3.5 pb-2">
              <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground">
                Greiti veiksmai
              </CardTitle>
            </CardHeader>
            <CardContent className="p-3.5 pt-0 space-y-2">
              <Button
                variant="outline"
                className="w-full justify-start text-xs h-8"
                onClick={onNewInvoice}
              >
                <Plus className="h-3.5 w-3.5 mr-2 text-primary" />
                Išrašyti naują sąskaitą
              </Button>
              <Button
                variant="outline"
                className="w-full justify-start text-xs h-8"
                onClick={() => onNavigate('clients')}
              >
                <Users className="h-3.5 w-3.5 mr-2 text-primary" />
                Valdyti klientus
              </Button>
              <Button
                variant="outline"
                className="w-full justify-start text-xs h-8"
                onClick={() => onNavigate('reports')}
              >
                <FileText className="h-3.5 w-3.5 mr-2 text-primary" />
                Mokesčių ir pajamų ataskaitos
              </Button>
              <Button
                variant="outline"
                className="w-full justify-start text-xs h-8"
                onClick={() => onNavigate('settings')}
              >
                <Shield className="h-3.5 w-3.5 mr-2 text-emerald-600" />
                Atsarginė kopija (.ivbackup)
              </Button>
            </CardContent>
          </Card>

          <Card className="bg-muted/20 border-dashed">
            <CardContent className="p-3.5 space-y-1.5 text-xs text-muted-foreground">
              <div className="font-semibold text-foreground flex items-center gap-1.5">
                <Shield className="h-3.5 w-3.5 text-emerald-600" />
                Saugi lokali apskaita
              </div>
              <p className="text-[11px] leading-relaxed">
                Visi duomenys saugomi tik jūsų macOS kompiuteryje SQLite duomenų bazėje. Nėra
                tinklo užklausų ar trečiųjų šalių serverių.
              </p>
            </CardContent>
          </Card>
        </div>
      </div>

      {/* Detalių modalas */}
      {isDetailOpen && selectedDetail && (
        <InvoiceDetailModal
          isOpen={isDetailOpen}
          invoiceDetail={selectedDetail}
          onClose={() => setIsDetailOpen(false)}
          onRefresh={loadDashboard}
          onDuplicateToDraft={(d) => {
            setSelectedDetail({
              ...d,
              invoice: {
                ...d.invoice,
                id: '',
                status: 'draft',
                fullNumber: null,
                number: null,
                paidCents: 0,
              },
            });
            setIsEditorOpen(true);
          }}
        />
      )}

      {/* Juodraščio redaktoriaus modalas */}
      {isEditorOpen && (
        <InvoiceEditorModal
          isOpen={isEditorOpen}
          invoiceDetail={selectedDetail}
          onClose={() => setIsEditorOpen(false)}
          onSaved={loadDashboard}
        />
      )}
    </div>
  );
}
