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
import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Badge } from '@/components/ui/badge';
import { formatMoneyEur } from '@/lib/money';
import { getCurrentYearRange, getCurrentMonthRange } from '@/lib/date';
import { useToast } from '@/components/ui/toast';
import { BarChart3, PieChart, Users, Clock } from 'lucide-react';

export function ReportsPage() {
  const toast = useToast();
  const { activeSeller } = useSeller();

  const defaultRange = getCurrentYearRange();
  const [dateFrom, setDateFrom] = useState(defaultRange.dateFrom);
  const [dateTo, setDateTo] = useState(defaultRange.dateTo);
  const [summary, setSummary] = useState<ReportSummary | null>(null);

  const loadReports = async () => {
    try {
      const data = await getReportSummary(activeSeller?.id || null, dateFrom, dateTo);
      setSummary(data);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sugeneruoti ataskaitos');
    }
  };

  useEffect(() => {
    loadReports();
  }, [activeSeller, dateFrom, dateTo]);

  // Formatuojame duomenis Recharts grafikui
  const chartData = (summary?.monthlyBreakdown || []).map((m) => ({
    month: m.month,
    'Išrašyta (€)': m.totalCents / 100,
    'Surinkta (€)': m.collectedCents / 100,
  }));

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

  return (
    <div className="space-y-5">
      {/* Antraštė ir laikotarpio parinkiklis */}
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Finansinės Ataskaitos</h1>
          <p className="text-xs text-muted-foreground">
            Pajamų dinamika, PVM suvestinė ir gautinų sumų senėjimo analizė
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
            <Input
              type="date"
              value={dateFrom}
              onChange={(e) => setDateFrom(e.target.value)}
              className="h-7 w-32 text-[11px]"
            />
            <span className="text-muted-foreground">Iki:</span>
            <Input
              type="date"
              value={dateTo}
              onChange={(e) => setDateTo(e.target.value)}
              className="h-7 w-32 text-[11px]"
            />
          </div>
        </div>
      </div>

      {/* Grafikas: Mėnesinė apyvarta ir pinigų srautai */}
      <Card>
        <CardHeader className="p-4 pb-2 border-b">
          <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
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
        {/* PVM ataskaita pagal tarifus */}
        <Card>
          <CardHeader className="p-4 pb-2 border-b">
            <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
              <PieChart className="h-4 w-4 text-primary" />
              PVM suvestinė pagal tarifus
            </CardTitle>
          </CardHeader>
          <CardContent className="p-0">
            {summary?.vatBreakdown && summary.vatBreakdown.length > 0 ? (
              <table className="w-full text-xs">
                <thead className="bg-muted/40 border-b">
                  <tr>
                    <th className="p-2.5 text-left">PVM tarifas</th>
                    <th className="p-2.5 text-right">Suma be PVM</th>
                    <th className="p-2.5 text-right">PVM suma</th>
                    <th className="p-2.5 text-right">Bendra suma</th>
                  </tr>
                </thead>
                <tbody className="divide-y font-mono">
                  {summary.vatBreakdown.map((v, idx) => (
                    <tr key={idx} className="hover:bg-muted/20">
                      <td className="p-2.5 font-semibold">
                        <Badge variant="outline">{v.rateBasisPoints / 100}%</Badge>
                      </td>
                      <td className="p-2.5 text-right">{formatMoneyEur(v.netAmountCents)}</td>
                      <td className="p-2.5 text-right text-muted-foreground">
                        {formatMoneyEur(v.taxAmountCents)}
                      </td>
                      <td className="p-2.5 text-right font-bold">
                        {formatMoneyEur(v.grossAmountCents)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <div className="p-6 text-center text-xs text-muted-foreground">
                PVM duomenų pasirinktame intervale nėra.
              </div>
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
                  <th className="p-2.5 text-right w-36">Apmokėta suma</th>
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
