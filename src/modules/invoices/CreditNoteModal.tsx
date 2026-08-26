import { useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { InvoiceDetail, InvoiceItemInput } from '@/bindings/api';
import { createCreditNote } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { useToast } from '@/components/ui/toast';
import {
  calculateLine,
  calculateDocumentTotals,
  formatMoneyEur,
  parseMoneyCents,
  parseQuantityMicros,
  formatQuantity,
} from '@/lib/money';
import { getTodayDateString } from '@/lib/date';
import { FileMinus } from 'lucide-react';

interface CreditNoteModalProps {
  isOpen: boolean;
  invoiceDetail: InvoiceDetail;
  onClose: () => void;
  onSaved: (creditDetail: InvoiceDetail) => void;
}

interface EditableCreditItem {
  id?: string;
  description: string;
  unit: string;
  quantityStr: string;
  unitPriceStr: string;
  taxRateBp: number;
}

export function CreditNoteModal({
  isOpen,
  invoiceDetail,
  onClose,
  onSaved,
}: CreditNoteModalProps) {
  const toast = useToast();
  const { series, refreshTaxAndSeries } = useSeller();
  const [isSaving, setIsSaving] = useState(false);

  const [seriesId, setSeriesId] = useState('');
  const [issueDate, setIssueDate] = useState(getTodayDateString());
  const [reason, setReason] = useState('Prekių grąžinimas / Paslaugų kainos korekcija');

  const [items, setItems] = useState<EditableCreditItem[]>([]);

  // Inicializuojame kreditinių seriją
  useEffect(() => {
    const creditSeries = series.find((s) => s.docType === 'credit_note' && s.isActive) || series[0];
    if (creditSeries) {
      setSeriesId(creditSeries.id);
    }
  }, [series]);

  // Inicializuojame eilutes iš originalios sąskaitos
  useEffect(() => {
    if (invoiceDetail && invoiceDetail.items.length > 0) {
      setItems(
        invoiceDetail.items.map((it) => ({
          description: it.description,
          unit: it.unit,
          quantityStr: formatQuantity(it.quantityMicros),
          unitPriceStr: (it.unitPriceCents / 100).toFixed(2).replace('.', ','),
          taxRateBp: it.taxRateBasisPoints,
        }))
      );
    }
  }, [invoiceDetail, isOpen]);

  // Realaus laiko sumos
  const calculatedItems = items.map((it) => {
    let qtyMicros = 1000000;
    try {
      qtyMicros = parseQuantityMicros(it.quantityStr);
    } catch (_) {}

    let priceCents = 0;
    try {
      priceCents = parseMoneyCents(it.unitPriceStr);
    } catch (_) {}

    return calculateLine(qtyMicros, priceCents, it.taxRateBp);
  });

  const totals = calculateDocumentTotals(calculatedItems);

  const updateItem = (index: number, field: keyof EditableCreditItem, value: any) => {
    setItems((prev) => {
      const next = [...prev];
      next[index] = { ...next[index], [field]: value };
      return next;
    });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!seriesId) {
      toast.error('Klaida', 'Nepasirinkta kreditinių sąskaitų serija');
      return;
    }
    if (!reason.trim()) {
      toast.error('Klaida', 'Privaloma nurodyti kreditavimo priežastį');
      return;
    }

    const itemInputs: InvoiceItemInput[] = items.map((it, idx) => {
      const calc = calculatedItems[idx];
      return {
        id: null,
        description: it.description.trim() || 'Kredituojama pozicija',
        unit: it.unit.trim() || 'vnt.',
        quantityMicros: calc.quantityMicros,
        unitPriceCents: calc.unitPriceCents,
        taxRateBasisPoints: calc.taxRateBasisPoints,
        taxProfileId: null,
      };
    });

    try {
      setIsSaving(true);
      const creditDetail = await createCreditNote({
        originalInvoiceId: invoiceDetail.invoice.id,
        seriesId,
        issueDate,
        reason: reason.trim(),
        items: itemInputs,
      });

      toast.success(
        'Kreditinė sąskaita išrašyta',
        `Priskirtas numeris: ${creditDetail.invoice.fullNumber}`
      );
      await refreshTaxAndSeries();
      onSaved(creditDetail);
      onClose();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išrašyti kreditinės sąskaitos');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title={`Išrašyti kreditinę sąskaitą: ${invoiceDetail.invoice.fullNumber || ''}`}
      description="Kreditinė sąskaita anuliuoja arba sumažina originalios sąskaitos gautiną sumą"
      maxWidth="2xl"
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        <div className="grid grid-cols-3 gap-3 bg-muted/20 p-3 rounded-lg border">
          <div className="space-y-1">
            <label className="text-xs font-semibold">Kreditinių serija *</label>
            <Select value={seriesId} onChange={(e) => setSeriesId(e.target.value)}>
              {series
                .filter((s) => s.docType === 'credit_note' && s.isActive)
                .map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.series} (Kitas numeris: #{s.nextNumber})
                  </option>
                ))}
            </Select>
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Išrašymo data *</label>
            <Input
              type="date"
              value={issueDate}
              onChange={(e) => setIssueDate(e.target.value)}
              required
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Pirkėjas</label>
            <div className="h-8 flex items-center px-2 rounded border bg-muted/50 text-xs font-medium truncate">
              {invoiceDetail.client?.name || '-'}
            </div>
          </div>

          <div className="space-y-1 col-span-3">
            <label className="text-xs font-semibold">Kreditavimo priežastis *</label>
            <Input
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              placeholder="Pvz.: Prekių grąžinimas / Sumos perskaičiavimas"
              required
            />
          </div>
        </div>

        {/* Kredituojamų eilučių sąrašas */}
        <div className="space-y-1.5">
          <div className="text-xs font-bold text-muted-foreground uppercase">
            Kredituojamos pozicijos
          </div>
          <div className="border rounded-md overflow-hidden bg-card">
            <table className="w-full text-xs">
              <thead className="bg-muted/50 border-b">
                <tr>
                  <th className="p-2 text-left w-6">#</th>
                  <th className="p-2 text-left">Aprašymas</th>
                  <th className="p-2 text-left w-16">Vnt.</th>
                  <th className="p-2 text-right w-24">Kiekis</th>
                  <th className="p-2 text-right w-28">Kaina be PVM</th>
                  <th className="p-2 text-right w-28">Kredituojama suma</th>
                </tr>
              </thead>
              <tbody className="divide-y">
                {items.map((item, idx) => {
                  const calc = calculatedItems[idx];
                  return (
                    <tr key={idx} className="hover:bg-muted/20">
                      <td className="p-2 text-muted-foreground text-center">{idx + 1}</td>
                      <td className="p-2">
                        <Input
                          value={item.description}
                          onChange={(e) => updateItem(idx, 'description', e.target.value)}
                          className="h-7"
                        />
                      </td>
                      <td className="p-2">
                        <Input
                          value={item.unit}
                          onChange={(e) => updateItem(idx, 'unit', e.target.value)}
                          className="h-7"
                        />
                      </td>
                      <td className="p-2">
                        <Input
                          value={item.quantityStr}
                          onChange={(e) => updateItem(idx, 'quantityStr', e.target.value)}
                          className="h-7 text-right font-mono"
                        />
                      </td>
                      <td className="p-2">
                        <Input
                          value={item.unitPriceStr}
                          onChange={(e) => updateItem(idx, 'unitPriceStr', e.target.value)}
                          className="h-7 text-right font-mono"
                        />
                      </td>
                      <td className="p-2 text-right font-mono font-semibold text-destructive">
                        -{formatMoneyEur(calc.totalCents)}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </div>

        {/* Bendra suma */}
        <div className="flex justify-between items-center p-3 rounded-lg border bg-destructive/10 text-destructive text-sm font-bold">
          <span>Bendra kredituojama suma:</span>
          <span className="font-mono text-base">-{formatMoneyEur(totals.totalCents)}</span>
        </div>

        <div className="flex justify-end gap-2 pt-2 border-t border-border">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            Atšaukti
          </Button>
          <Button type="submit" variant="destructive" size="sm" disabled={isSaving || totals.totalCents <= 0}>
            <FileMinus className="h-4 w-4 mr-1.5" />
            {isSaving ? 'Išrašoma...' : 'Išrašyti kreditinę sąskaitą'}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
