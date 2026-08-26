import { useState, useEffect } from 'react';
import { DashboardSummary } from '@/bindings/api';
import { getDashboardSummary, getInvoiceDetail } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { formatMoneyEur } from '@/lib/money';
import {
  TrendingUp,
  CreditCard,
  Clock,
  AlertCircle,
  Plus,
  FileText,
  Users,
  Shield,
  ArrowUpRight,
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
  const { activeSeller } = useSeller();

  const [summary, setSummary] = useState<DashboardSummary | null>(null);

  const [selectedDetail, setSelectedDetail] = useState<any>(null);
  const [isDetailOpen, setIsDetailOpen] = useState(false);
  const [isEditorOpen, setIsEditorOpen] = useState(false);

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

  return (
    <div className="space-y-5">
      {/* Pasveikinimas ir greiti veiksmai */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Finansinė Suvestinė</h1>
          <p className="text-xs text-muted-foreground">
            {activeSeller ? `${activeSeller.name} apskaitos apžvalga` : 'Pasirinkite arba sukurkite pardavėjo profilį'}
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
        {/* Mėnesio apyvarta */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Mėnesio apyvarta (išrašyta)
            </CardTitle>
            <TrendingUp className="h-4 w-4 text-primary" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-foreground">
              {formatMoneyEur(summary?.currentMonthRevenueCents || 0)}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              Bendra visų laikų: {formatMoneyEur(summary?.totalRevenueCents || 0)}
            </p>
          </CardContent>
        </Card>

        {/* Mėnesio gautos pajamos */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Mėnesio gautos įplaukos
            </CardTitle>
            <CreditCard className="h-4 w-4 text-emerald-600 dark:text-emerald-400" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-emerald-600 dark:text-emerald-400">
              {formatMoneyEur(summary?.collectedMonthCents || 0)}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              Faktiškai gauti pinigai į banką
            </p>
          </CardContent>
        </Card>

        {/* Gautinos sumos */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Neapmokėtas likutis
            </CardTitle>
            <Clock className="h-4 w-4 text-amber-500" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-foreground">
              {formatMoneyEur(summary?.outstandingCents || 0)}
            </div>
            <p className="text-[11px] text-muted-foreground mt-1">
              Laukiama klientų apmokėjimų
            </p>
          </CardContent>
        </Card>

        {/* Pradelstos sąskaitos */}
        <Card className={summary?.overdueCount ? 'border-destructive/40 bg-destructive/5' : ''}>
          <CardHeader className="flex flex-row items-center justify-between pb-2 p-3.5">
            <CardTitle className="text-xs font-medium text-muted-foreground">
              Pradelsti apmokėjimai
            </CardTitle>
            <AlertCircle className="h-4 w-4 text-destructive" />
          </CardHeader>
          <CardContent className="p-3.5 pt-0">
            <div className="text-xl font-bold tracking-tight font-mono text-destructive">
              {formatMoneyEur(summary?.overdueCents || 0)}
            </div>
            <p className="text-[11px] text-destructive font-medium mt-1">
              {summary?.overdueCount || 0} pradelstų dokumentų
            </p>
          </CardContent>
        </Card>
      </div>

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
                            : 'outline'
                        }
                      >
                        {inv.paymentStatus === 'paid'
                          ? 'Apmokėta'
                          : inv.paymentStatus === 'overdue'
                          ? 'Pradelsta'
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
                PVM ir pajamų ataskaitos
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
