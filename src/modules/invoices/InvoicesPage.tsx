import { useState, useEffect, useMemo, useCallback } from 'react';
import { ColumnDef } from '@tanstack/react-table';
import { DashboardSummary, Invoice, InvoiceDetail } from '@/bindings/api';
import { getDashboardSummary, getInvoices, getInvoiceDetail, deleteInvoice, exportInvoicesXlsx } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { DataTable, SortableHeader } from '@/components/data-table/DataTable';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Badge } from '@/components/ui/badge';
import {
  Plus,
  Search,
  Download,
  FileText,
  FileMinus,
  Edit,
  Trash2,
  Eye,
} from 'lucide-react';
import { formatMoneyEur } from '@/lib/money';
import { calculateInvoiceTaxReserve, calculateIvTaxes, isTaxYearSupported } from '@/lib/taxes';
import { useToast } from '@/components/ui/toast';
import { save } from '@tauri-apps/plugin-dialog';
import { InvoiceEditorModal } from './InvoiceEditorModal';
import { InvoiceDetailModal } from './InvoiceDetailModal';
import { Modal } from '@/components/ui/modal';

const formatInvoiceFilterDate = (value: string) => {
  const [year, month, day] = value.split('-');
  return year && month && day ? `${year}/${month}/${day}` : '';
};

export function InvoicesPage() {
  const toast = useToast();
  const { activeSeller } = useSeller();

  const [invoices, setInvoices] = useState<Invoice[]>([]);
  const [taxSummary, setTaxSummary] = useState<DashboardSummary | null>(null);
  const [totalCount, setTotalCount] = useState(0);
  const [page, setPage] = useState(1);
  const pageSize = 25;
  const [isLoading, setIsLoading] = useState(true);

  // Filtrai
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState('all');
  const [paymentStatusFilter, setPaymentStatusFilter] = useState('all');
  const [kindFilter, setKindFilter] = useState('all');
  const [dateFrom, setDateFrom] = useState('');
  const [dateTo, setDateTo] = useState('');

  // Modalų būsenos
  const [isEditorOpen, setIsEditorOpen] = useState(false);
  const [isDetailOpen, setIsDetailOpen] = useState(false);
  const [selectedDetail, setSelectedDetail] = useState<InvoiceDetail | null>(null);
  const [invoiceToDelete, setInvoiceToDelete] = useState<Invoice | null>(null);
  const [deleteStep, setDeleteStep] = useState<1 | 2>(1);
  const [deleteConfirmation, setDeleteConfirmation] = useState('');
  const [isDeleting, setIsDeleting] = useState(false);

  const loadInvoices = useCallback(async () => {
    try {
      setIsLoading(true);
      const invoiceQuery = {
        sellerProfileId: activeSeller?.id || null,
        clientId: null,
        status: statusFilter !== 'all' ? statusFilter : null,
        paymentStatus: paymentStatusFilter !== 'all' ? paymentStatusFilter : null,
        kind: kindFilter !== 'all' ? kindFilter : null,
        dateFrom: dateFrom || null,
        dateTo: dateTo || null,
        search: search.trim() || null,
        sortBy: 'issue_date',
        sortDirection: 'desc',
        page,
        pageSize,
      };
      const [res, dashboard] = await Promise.all([
        getInvoices(invoiceQuery),
        getDashboardSummary(activeSeller?.id || null),
      ]);

      setInvoices(res.invoices);
      setTotalCount(res.totalCount);
      setTaxSummary(dashboard);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko užkrauti sąskaitų');
    } finally {
      setIsLoading(false);
    }
  }, [activeSeller, statusFilter, paymentStatusFilter, kindFilter, dateFrom, dateTo, search, page, pageSize]);

  useEffect(() => {
    loadInvoices();
  }, [loadInvoices]);

  const handleRowClick = async (inv: Invoice) => {
    try {
      const detail = await getInvoiceDetail(inv.id);
      setSelectedDetail(detail);
      if (inv.status === 'draft') {
        setIsEditorOpen(true);
      } else {
        setIsDetailOpen(true);
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko atverti sąskaitos detalių');
    }
  };

  const closeDeleteModal = () => {
    if (isDeleting) return;
    setInvoiceToDelete(null);
    setDeleteStep(1);
    setDeleteConfirmation('');
  };

  const handleDeleteInvoice = async () => {
    if (!invoiceToDelete || deleteConfirmation.trim().toLocaleLowerCase('lt-LT') !== 'patvirtinu') return;
    try {
      setIsDeleting(true);
      await deleteInvoice(invoiceToDelete.id);
      toast.success('Ištrinta', 'Sąskaita sėkmingai ištrinta');
      closeDeleteModal();
      loadInvoices();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko ištrinti sąskaitos');
    }
    finally {
      setIsDeleting(false);
    }
  };

  const handleExportXlsx = async () => {
    try {
      const filePath = await save({
        filters: [{ name: 'Excel failas', extensions: ['xlsx'] }],
        defaultPath: `saskaitos_${new Date().toISOString().split('T')[0]}.xlsx`,
      });
      if (filePath) {
        await exportInvoicesXlsx(
          {
            sellerProfileId: activeSeller?.id || null,
            clientId: null,
            status: statusFilter !== 'all' ? statusFilter : null,
            paymentStatus: paymentStatusFilter !== 'all' ? paymentStatusFilter : null,
            kind: kindFilter !== 'all' ? kindFilter : null,
            dateFrom: dateFrom || null,
            dateTo: dateTo || null,
            search: search.trim() || null,
            sortBy: 'issue_date',
            sortDirection: 'desc',
            page: 1,
            pageSize: 100000,
          },
          filePath
        );
        toast.success('Eksportuota', 'Sąskaitų sąrašas išsaugotas į Excel failą');
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko eksportuoti Excel failo');
    }
  };

  const taxProfile = activeSeller?.taxProfile ?? {
    minimumPsdMonths: activeSeller?.isHealthInsured ? 0 : 12,
    pensionAccumulation3Percent: false,
    vsdExempt: false,
  };
  const taxBreakdown = useMemo(() => {
    if (!taxSummary || !isTaxYearSupported(taxSummary.taxYear)) return null;
    return calculateIvTaxes(taxSummary.taxYearRevenueCents, {
      ...taxProfile,
      taxYear: taxSummary.taxYear,
    });
  }, [taxSummary, taxProfile.minimumPsdMonths, taxProfile.pensionAccumulation3Percent, taxProfile.vsdExempt]);

  const columns = useMemo<ColumnDef<Invoice>[]>(
    () => [
      {
        accessorKey: 'fullNumber',
        header: ({ column }) => <SortableHeader title="Dokumento Nr." column={column} />,
        cell: ({ row }) => {
          const isCredit = row.original.kind === 'credit_note';
          return (
            <div className="flex items-center gap-1.5 font-mono font-bold">
              {isCredit ? (
                <FileMinus className="h-3.5 w-3.5 text-destructive shrink-0" />
              ) : (
                <FileText className="h-3.5 w-3.5 text-primary shrink-0" />
              )}
              <span className={isCredit ? 'text-destructive' : 'text-foreground'}>
                {row.original.fullNumber || '(Juodraštis)'}
              </span>
            </div>
          );
        },
      },
      {
        accessorKey: 'issueDate',
        header: ({ column }) => <SortableHeader title="Išrašymo data" column={column} />,
        cell: ({ row }) => (
          <span className="font-mono text-[11px] text-muted-foreground">
            {row.original.issueDate}
          </span>
        ),
      },
      {
        accessorKey: 'dueDate',
        header: ({ column }) => <SortableHeader title="Terminas" column={column} />,
        cell: ({ row }) => (
          <span className="font-mono text-[11px] text-muted-foreground">
            {row.original.dueDate}
          </span>
        ),
      },
      {
        accessorKey: 'totalCents',
        header: ({ column }) => (
          <div className="flex justify-center">
            <SortableHeader title="Suma" column={column} />
          </div>
        ),
        cell: ({ row }) => (
          <div className="text-center font-mono font-bold">
            {formatMoneyEur(row.original.totalCents)}
          </div>
        ),
      },
      {
        id: 'taxReserve',
        header: 'Mokesčiams (prog.)',
        cell: ({ row }) => {
          if (row.original.status !== 'issued') {
            return <span className="text-muted-foreground">—</span>;
          }

          const reserve = taxBreakdown
            ? calculateInvoiceTaxReserve(row.original.totalCents, taxBreakdown)
            : null;

          if (!reserve) {
            return <span className="text-muted-foreground" title="Trūksta duomenų tiksliai metinei mokesčių prognozei">—</span>;
          }

          return (
            <div
              className={row.original.totalCents < 0 ? 'text-center font-mono text-emerald-600' : 'text-center font-mono font-semibold text-amber-600'}
              title={`Rezervas pagal dabartinę ${reserve.formatted.effectiveTaxRate} metinę mokesčių prognozę`}
            >
              {reserve.formatted.reserve}
            </div>
          );
        },
      },
      {
        accessorKey: 'paymentStatus',
        header: 'Apmokėjimas',
        cell: ({ row }) => {
          const inv = row.original;
          if (inv.status === 'draft') {
            return <Badge variant="muted">Juodraštis</Badge>;
          }
          if (inv.kind === 'credit_note') {
            return <Badge variant="destructive">Kreditinė</Badge>;
          }
          switch (inv.paymentStatus) {
            case 'paid':
              return <Badge variant="success">Apmokėta</Badge>;
            case 'partial':
              return <Badge variant="warning">Dalinai</Badge>;
            case 'overdue':
              return <Badge variant="destructive">Pradelsta</Badge>;
            case 'credited':
              return <Badge variant="muted">Kredituota</Badge>;
            default:
              return <Badge variant="outline">Neapmokėta</Badge>;
          }
        },
      },
      {
        id: 'actions',
        header: '',
        cell: ({ row }) => {
          const inv = row.original;
          return (
            <div className="flex items-center justify-end gap-1">
              <>
                {inv.status === 'draft' ? (
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    onClick={(e) => {
                      e.stopPropagation();
                      handleRowClick(inv);
                    }}
                    title="Redaguoti juodraštį"
                  >
                    <Edit className="h-3.5 w-3.5" />
                  </Button>
                ) : (
                <Button
                  variant="ghost"
                  size="icon-sm"
                  onClick={(e) => {
                    e.stopPropagation();
                    handleRowClick(inv);
                  }}
                  title="Peržiūrėti detales"
                >
                  <Eye className="h-3.5 w-3.5 text-primary" />
                </Button>
                )}
                <Button
                  variant="ghost"
                  size="icon-sm"
                  onClick={(e) => {
                    e.stopPropagation();
                    setInvoiceToDelete(inv);
                    setDeleteStep(1);
                    setDeleteConfirmation('');
                  }}
                  className="text-muted-foreground hover:text-destructive"
                  title="Ištrinti sąskaitą"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </Button>
              </>
            </div>
          );
        },
      },
    ],
    [taxBreakdown]
  );

  const pageCount = Math.ceil(totalCount / pageSize) || 1;

  return (
    <div className="space-y-4">
      {/* Antraštė ir veiksmai */}
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Sąskaitos Faktūros</h1>
          <p className="text-xs text-muted-foreground">
            Išrašytų sąskaitų ir juodraščių registras ({totalCount})
          </p>
          <p className="mt-1 text-[11px] text-muted-foreground">
            „Mokesčiams“ – proporcingas rezervas pagal dabartinę metinę prognozę; galutinę sumą lemia visų metų pajamos ir išlaidos.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={handleExportXlsx}>
            <Download className="h-3.5 w-3.5 mr-1.5" />
            Eksportuoti Excel
          </Button>
          <Button
            size="sm"
            onClick={() => {
              setSelectedDetail(null);
              setIsEditorOpen(true);
            }}
          >
            <Plus className="h-3.5 w-3.5 mr-1.5" />
            Nauja sąskaita
          </Button>
        </div>
      </div>

      {/* Filtrų juosta */}
      <div className="grid min-w-0 grid-cols-1 gap-2.5 bg-card p-3 rounded-lg border text-xs sm:grid-cols-2 xl:grid-cols-5">
        <div className="relative min-w-0 sm:col-span-2 xl:col-span-1">
          <Search className="absolute left-2.5 top-2.5 h-3.5 w-3.5 text-muted-foreground" />
          <Input
            value={search}
            onChange={(e) => {
              setSearch(e.target.value);
              setPage(1);
            }}
            placeholder="Ieškoti pagal numerį ar pirkėją..."
            className="pl-8 h-8"
          />
        </div>

        <div className="min-w-0">
          <Select
            value={statusFilter}
            onChange={(e) => {
              setStatusFilter(e.target.value);
              setPage(1);
            }}
            className="h-8"
          >
            <option value="all">Visos būsenos</option>
            <option value="draft">Tik juodraščiai</option>
            <option value="issued">Tik išrašytos</option>
          </Select>
        </div>

        <div className="min-w-0">
          <Select
            value={paymentStatusFilter}
            onChange={(e) => {
              setPaymentStatusFilter(e.target.value);
              setPage(1);
            }}
            className="h-8"
          >
            <option value="all">Visi apmokėjimai</option>
            <option value="unpaid">Neapmokėta</option>
            <option value="partial">Dalinai apmokėta</option>
            <option value="paid">Apmokėta</option>
            <option value="overdue">Pradelsta</option>
          </Select>
        </div>

        <div className="min-w-0">
          <Select
            value={kindFilter}
            onChange={(e) => {
              setKindFilter(e.target.value);
              setPage(1);
            }}
            className="h-8"
          >
            <option value="all">Visi tipai</option>
            <option value="invoice">Paprastos sąskaitos</option>
            <option value="credit_note">Kreditinės sąskaitos</option>
          </Select>
        </div>

        <div className="grid min-w-0 grid-cols-2 gap-1.5">
          <div className="relative">
            <Input
              type="text"
              value={formatInvoiceFilterDate(dateFrom)}
              placeholder="YYYY/MM/DD"
              readOnly
              tabIndex={-1}
              className="h-8 min-w-0 text-[11px] pointer-events-none"
            />
            <Input
              type="date"
              value={dateFrom}
              onChange={(e) => {
                setDateFrom(e.target.value);
                setPage(1);
              }}
              aria-label="Data nuo"
              className="absolute inset-0 h-8 min-w-0 cursor-pointer opacity-0"
            />
          </div>
          <div className="relative">
            <Input
              type="text"
              value={formatInvoiceFilterDate(dateTo)}
              placeholder="YYYY/MM/DD"
              readOnly
              tabIndex={-1}
              className="h-8 min-w-0 text-[11px] pointer-events-none"
            />
            <Input
              type="date"
              value={dateTo}
              onChange={(e) => {
                setDateTo(e.target.value);
                setPage(1);
              }}
              aria-label="Data iki"
              className="absolute inset-0 h-8 min-w-0 cursor-pointer opacity-0"
            />
          </div>
        </div>
      </div>

      {/* Lentelė */}
      <DataTable
        columns={columns}
        data={invoices}
        pageCount={pageCount}
        page={page}
        onPageChange={setPage}
        isLoading={isLoading}
        emptyMessage="Sąskaitų pagal pasirinktus filtrus nerasta."
        onRowClick={handleRowClick}
      />

      {/* Juodraščio redaktorius */}
      {isEditorOpen && (
        <InvoiceEditorModal
          isOpen={isEditorOpen}
          invoiceDetail={selectedDetail}
          onClose={() => setIsEditorOpen(false)}
          onSaved={(detail) => {
            setInvoices((current) => [detail.invoice, ...current.filter((invoice) => invoice.id !== detail.invoice.id)]);
            void loadInvoices();
          }}
        />
      )}

      {/* Išrašytos sąskaitos detalių peržiūra */}
      {isDetailOpen && selectedDetail && (
        <InvoiceDetailModal
          isOpen={isDetailOpen}
          invoiceDetail={selectedDetail}
          onClose={() => setIsDetailOpen(false)}
          onRefresh={async () => {
            const updated = await getInvoiceDetail(selectedDetail.invoice.id);
            setSelectedDetail(updated);
            loadInvoices();
          }}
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

      <Modal
        isOpen={!!invoiceToDelete}
        onClose={closeDeleteModal}
        title={deleteStep === 1 ? 'Ištrinti sąskaitą?' : 'Galutinis patvirtinimas'}
        description={
          deleteStep === 1
            ? `Sąskaita ${invoiceToDelete?.fullNumber || 'be numerio'} bus negrįžtamai pašalinta.`
            : 'Įveskite „Patvirtinu“, kad ištrintumėte sąskaitą.'
        }
        maxWidth="sm"
      >
        {deleteStep === 1 ? (
          <div className="space-y-4">
            <p className="text-sm text-muted-foreground">
              Ar tikrai norite tęsti? Ištrintos sąskaitos atkurti negalima.
            </p>
            <div className="flex justify-end gap-2">
              <Button variant="outline" size="sm" onClick={closeDeleteModal}>
                Ne, palikti
              </Button>
              <Button variant="destructive" size="sm" onClick={() => setDeleteStep(2)}>
                Taip, tęsti
              </Button>
            </div>
          </div>
        ) : (
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              void handleDeleteInvoice();
            }}
          >
            <Input
              value={deleteConfirmation}
              onChange={(event) => setDeleteConfirmation(event.target.value)}
              placeholder="Patvirtinu"
              autoFocus
              disabled={isDeleting}
            />
            <div className="flex justify-end gap-2">
              <Button type="button" variant="outline" size="sm" onClick={closeDeleteModal} disabled={isDeleting}>
                Atšaukti
              </Button>
              <Button
                type="submit"
                variant="destructive"
                size="sm"
                disabled={deleteConfirmation.trim().toLocaleLowerCase('lt-LT') !== 'patvirtinu' || isDeleting}
              >
                {isDeleting ? 'Trinama...' : 'Ištrinti negrįžtamai'}
              </Button>
            </div>
          </form>
        )}
      </Modal>
    </div>
  );
}
