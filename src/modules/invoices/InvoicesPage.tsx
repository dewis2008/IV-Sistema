import { useState, useEffect, useMemo, useCallback } from 'react';
import { ColumnDef } from '@tanstack/react-table';
import { Invoice, InvoiceDetail } from '@/bindings/api';
import { getInvoices, getInvoiceDetail, deleteDraft, exportInvoicesCsv } from '@/lib/ipc';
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
import { useToast } from '@/components/ui/toast';
import { save } from '@tauri-apps/plugin-dialog';
import { InvoiceEditorModal } from './InvoiceEditorModal';
import { InvoiceDetailModal } from './InvoiceDetailModal';

export function InvoicesPage() {
  const toast = useToast();
  const { activeSeller } = useSeller();

  const [invoices, setInvoices] = useState<Invoice[]>([]);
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

  const loadInvoices = useCallback(async () => {
    try {
      setIsLoading(true);
      const res = await getInvoices({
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
      });

      setInvoices(res.invoices);
      setTotalCount(res.totalCount);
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

  const handleDeleteDraft = async (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    if (!window.confirm('Ar tikrai norite ištrinti šį juodraštį?')) return;

    try {
      await deleteDraft(id);
      toast.success('Ištrinta', 'Sąskaitos juodraštis sėkmingai ištrintas');
      loadInvoices();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko ištrinti juodraščio');
    }
  };

  const handleExportCsv = async () => {
    try {
      const filePath = await save({
        filters: [{ name: 'CSV failas', extensions: ['csv'] }],
        defaultPath: `saskaitos_${new Date().toISOString().split('T')[0]}.csv`,
      });
      if (filePath) {
        await exportInvoicesCsv(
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
        toast.success('Eksportuota', 'Sąskaitų sąrašas išsaugotas į CSV');
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko eksportuoti CSV');
    }
  };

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
        accessorKey: 'subtotalCents',
        header: () => <div className="text-right">Be PVM</div>,
        cell: ({ row }) => (
          <div className="text-right font-mono text-[11px]">
            {formatMoneyEur(row.original.subtotalCents)}
          </div>
        ),
      },
      {
        accessorKey: 'taxCents',
        header: () => <div className="text-right">PVM</div>,
        cell: ({ row }) => (
          <div className="text-right font-mono text-[11px] text-muted-foreground">
            {formatMoneyEur(row.original.taxCents)}
          </div>
        ),
      },
      {
        accessorKey: 'totalCents',
        header: ({ column }) => (
          <div className="text-right">
            <SortableHeader title="Bendra suma" column={column} />
          </div>
        ),
        cell: ({ row }) => (
          <div className="text-right font-mono font-bold">
            {formatMoneyEur(row.original.totalCents)}
          </div>
        ),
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
              {inv.status === 'draft' ? (
                <>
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
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    onClick={(e) => handleDeleteDraft(inv.id, e)}
                    className="text-muted-foreground hover:text-destructive"
                    title="Ištrinti juodraštį"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </>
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
            </div>
          );
        },
      },
    ],
    []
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
        </div>

        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={handleExportCsv}>
            <Download className="h-3.5 w-3.5 mr-1.5" />
            Eksportuoti CSV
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
      <div className="grid grid-cols-6 gap-2.5 bg-card p-3 rounded-lg border text-xs">
        <div className="col-span-2 relative">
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

        <div>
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

        <div>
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

        <div>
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

        <div className="flex gap-1.5">
          <Input
            type="date"
            value={dateFrom}
            onChange={(e) => {
              setDateFrom(e.target.value);
              setPage(1);
            }}
            placeholder="Nuo"
            className="h-8 text-[11px]"
          />
          <Input
            type="date"
            value={dateTo}
            onChange={(e) => {
              setDateTo(e.target.value);
              setPage(1);
            }}
            placeholder="Iki"
            className="h-8 text-[11px]"
          />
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
          onSaved={() => {
            loadInvoices();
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
    </div>
  );
}
