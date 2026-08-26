import React, { useState, useEffect, useMemo } from 'react';
import { ColumnDef } from '@tanstack/react-table';
import { Client } from '@/bindings/api';
import { getClients, archiveClient, exportClientsCsv } from '@/lib/ipc';
import { DataTable, SortableHeader } from '@/components/data-table/DataTable';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Badge } from '@/components/ui/badge';
import { Plus, Search, Download, Edit, Archive, ArchiveRestore } from 'lucide-react';
import { ClientModal } from './ClientModal';
import { useToast } from '@/components/ui/toast';
import { save } from '@tauri-apps/plugin-dialog';

export function ClientsPage() {
  const toast = useToast();
  const [clients, setClients] = useState<Client[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [search, setSearch] = useState('');
  const [includeArchived, setIncludeArchived] = useState(false);

  const [isModalOpen, setIsModalOpen] = useState(false);
  const [selectedClient, setSelectedClient] = useState<Client | null>(null);

  const loadClients = async () => {
    try {
      setIsLoading(true);
      const data = await getClients(includeArchived);
      setClients(data);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko užkrauti klientų');
    } finally {
      setIsLoading(false);
    }
  };

  useEffect(() => {
    loadClients();
  }, [includeArchived]);

  const handleArchiveToggle = async (c: Client, e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await archiveClient(c.id, !c.isArchived);
      toast.success(
        c.isArchived ? 'Klientas atstatytas' : 'Klientas suarchyvuotas',
        c.name
      );
      loadClients();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko pakeisti būsenos');
    }
  };

  const handleExportCsv = async () => {
    try {
      const filePath = await save({
        filters: [{ name: 'CSV failas', extensions: ['csv'] }],
        defaultPath: `klientai_${new Date().toISOString().split('T')[0]}.csv`,
      });
      if (filePath) {
        await exportClientsCsv(filePath);
        toast.success('Eksportuota', 'Klientų sąrašas išsaugotas į CSV');
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko eksportuoti CSV');
    }
  };

  const filteredClients = useMemo(() => {
    if (!search.trim()) return clients;
    const q = search.toLowerCase();
    return clients.filter(
      (c) =>
        c.name.toLowerCase().includes(q) ||
        (c.code && c.code.toLowerCase().includes(q)) ||
        (c.vatCode && c.vatCode.toLowerCase().includes(q)) ||
        c.address.toLowerCase().includes(q)
    );
  }, [clients, search]);

  const columns = useMemo<ColumnDef<Client>[]>(
    () => [
      {
        accessorKey: 'name',
        header: ({ column }) => <SortableHeader title="Klientas" column={column} />,
        cell: ({ row }) => (
          <div>
            <div className="font-semibold text-foreground">{row.original.name}</div>
            <div className="text-[11px] text-muted-foreground">{row.original.address}</div>
          </div>
        ),
      },
      {
        accessorKey: 'clientType',
        header: 'Tipas',
        cell: ({ row }) => (
          <Badge variant={row.original.clientType === 'company' ? 'secondary' : 'outline'}>
            {row.original.clientType === 'company' ? 'Įmonė' : 'Fizinis'}
          </Badge>
        ),
      },
      {
        accessorKey: 'code',
        header: 'Kodas',
        cell: ({ row }) => (
          <span className="font-mono text-[11px]">{row.original.code || '-'}</span>
        ),
      },
      {
        accessorKey: 'vatCode',
        header: 'PVM kodas',
        cell: ({ row }) => (
          <span className="font-mono text-[11px]">{row.original.vatCode || '-'}</span>
        ),
      },
      {
        id: 'contacts',
        header: 'Kontaktai',
        cell: ({ row }) => (
          <div className="text-[11px] text-muted-foreground">
            {row.original.email && <div>{row.original.email}</div>}
            {row.original.phone && <div>{row.original.phone}</div>}
            {!row.original.email && !row.original.phone && <span>-</span>}
          </div>
        ),
      },
      {
        accessorKey: 'isArchived',
        header: 'Būsena',
        cell: ({ row }) => (
          row.original.isArchived ? (
            <Badge variant="muted">Archyvuotas</Badge>
          ) : (
            <Badge variant="success">Aktyvus</Badge>
          )
        ),
      },
      {
        id: 'actions',
        header: '',
        cell: ({ row }) => (
          <div className="flex items-center justify-end gap-1">
            <Button
              variant="ghost"
              size="icon-sm"
              onClick={(e) => {
                e.stopPropagation();
                setSelectedClient(row.original);
                setIsModalOpen(true);
              }}
              title="Redaguoti"
            >
              <Edit className="h-3.5 w-3.5" />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              onClick={(e) => handleArchiveToggle(row.original, e)}
              title={row.original.isArchived ? 'Atstatyti' : 'Archyvuoti'}
            >
              {row.original.isArchived ? (
                <ArchiveRestore className="h-3.5 w-3.5 text-blue-600" />
              ) : (
                <Archive className="h-3.5 w-3.5 text-muted-foreground hover:text-destructive" />
              )}
            </Button>
          </div>
        ),
      },
    ],
    []
  );

  return (
    <div className="space-y-4">
      {/* Viršutinis valdymo skydelis */}
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-lg font-bold tracking-tight">Pirkėjai ir Klientai</h1>
          <p className="text-xs text-muted-foreground">
            Klientų duomenų bazė sąskaitų išrašymui ({filteredClients.length})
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
              setSelectedClient(null);
              setIsModalOpen(true);
            }}
          >
            <Plus className="h-3.5 w-3.5 mr-1.5" />
            Naujas klientas
          </Button>
        </div>
      </div>

      {/* Paieškos ir filtrų juosta */}
      <div className="flex items-center justify-between gap-3 bg-card p-2.5 rounded-lg border">
        <div className="relative flex-1 max-w-sm">
          <Search className="absolute left-2.5 top-2.5 h-3.5 w-3.5 text-muted-foreground" />
          <Input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Ieškoti pagal pavadinimą, kodą ar adresą..."
            className="pl-8 h-8"
          />
        </div>

        <label className="flex items-center gap-2 text-xs text-muted-foreground cursor-pointer select-none">
          <input
            type="checkbox"
            checked={includeArchived}
            onChange={(e) => setIncludeArchived(e.target.checked)}
            className="h-3.5 w-3.5 rounded border-input text-primary focus:ring-primary"
          />
          Rodyti suarchyvuotus
        </label>
      </div>

      {/* Lentelė */}
      <DataTable
        columns={columns}
        data={filteredClients}
        isLoading={isLoading}
        emptyMessage="Klientų nerasta. Spustelėkite „Naujas klientas“."
        onRowClick={(client) => {
          setSelectedClient(client);
          setIsModalOpen(true);
        }}
      />

      {isModalOpen && (
        <ClientModal
          isOpen={isModalOpen}
          client={selectedClient}
          onClose={() => setIsModalOpen(false)}
          onSaved={loadClients}
        />
      )}
    </div>
  );
}
