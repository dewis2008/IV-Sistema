import { Fragment, useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { Plus, Trash2, CheckCircle, Calculator } from 'lucide-react';
import { Client, InvoiceDetail, InvoiceItemInput } from '@/bindings/api';
import { saveDraft, getClients } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { useToast } from '@/components/ui/toast';
import {
  calculateLine,
  calculateDocumentTotals,
  formatMoneyEur,
  parseMoneyCents,
  parseQuantityMicros,
  formatQuantity,
  parseTimeQuantityMicros,
  formatTimeQuantity,
} from '@/lib/money';
import { getTodayDateString, addDaysToDate } from '@/lib/date';
import { IssueConfirmModal } from './IssueConfirmModal';

interface InvoiceEditorModalProps {
  isOpen: boolean;
  invoiceDetail?: InvoiceDetail | null;
  onClose: () => void;
  onSaved: (detail: InvoiceDetail) => void;
}

interface EditableItem {
  id?: string;
  description: string;
  unit: string;
  quantityStr: string;
  unitPriceStr: string;
}

export function InvoiceEditorModal({
  isOpen,
  invoiceDetail,
  onClose,
  onSaved,
}: InvoiceEditorModalProps) {
  const toast = useToast();
  const { activeSeller, series } = useSeller();

  const [clients, setClients] = useState<Client[]>([]);
  const [clientId, setClientId] = useState('');
  const [seriesId, setSeriesId] = useState('');
  const [issueDate, setIssueDate] = useState(getTodayDateString());
  const [serviceDate, setServiceDate] = useState(getTodayDateString());
  const [dueDate, setDueDate] = useState(addDaysToDate(getTodayDateString(), 14));
  const [notes, setNotes] = useState('');
  const [paymentTerms, setPaymentTerms] = useState('Pavedimu');

  const [items, setItems] = useState<EditableItem[]>([
    {
      description: '',
      unit: 'vnt.',
      quantityStr: '1',
      unitPriceStr: '0,00',
    },
  ]);

  const [isSaving, setIsSaving] = useState(false);
  const [isIssueModalOpen, setIsIssueModalOpen] = useState(false);
  const [savedDraftForIssue, setSavedDraftForIssue] = useState<InvoiceDetail | null>(null);

  // Užkrauname klientus
  useEffect(() => {
    getClients(false)
      .then((list) => {
        setClients(list);
        if (list.length > 0 && !clientId && !invoiceDetail) {
          setClientId(list[0].id);
        }
      })
      .catch(console.error);
  }, []);

  // Inicializuojame seriją
  useEffect(() => {
    if (series.length > 0 && !seriesId) {
      const defaultSeries = series.find((s) => s.docType === 'invoice' && s.isActive) || series[0];
      setSeriesId(defaultSeries.id);
    }
  }, [series, seriesId]);

  // Užpildome formą esamo juodraščio duomenimis
  useEffect(() => {
    if (invoiceDetail) {
      setClientId(invoiceDetail.invoice.clientId);
      if (invoiceDetail.invoice.seriesId) setSeriesId(invoiceDetail.invoice.seriesId);
      setIssueDate(invoiceDetail.invoice.issueDate);
      setServiceDate(invoiceDetail.invoice.serviceDate);
      setDueDate(invoiceDetail.invoice.dueDate);
      setNotes(invoiceDetail.invoice.notes || '');
      setPaymentTerms(invoiceDetail.invoice.paymentTerms || 'Pavedimu');

      if (invoiceDetail.items.length > 0) {
        setItems(
          invoiceDetail.items.map((it) => {
            const isTime = it.unit.toLowerCase().startsWith('val') || it.unit.toLowerCase() === 'h' || it.unit.toLowerCase() === 'h.';
            return {
              id: it.id,
              description: it.description,
              unit: it.unit,
              quantityStr: isTime ? formatTimeQuantity(it.quantityMicros) : formatQuantity(it.quantityMicros),
              unitPriceStr: (it.unitPriceCents / 100).toFixed(2).replace('.', ','),
            };
          })
        );
      }
    } else {
      setIssueDate(getTodayDateString());
      setServiceDate(getTodayDateString());
      setDueDate(addDaysToDate(getTodayDateString(), 14));
      setNotes('');
      setPaymentTerms('Pavedimu');
      setItems([
        {
          description: '',
          unit: 'vnt.',
          quantityStr: '1',
          unitPriceStr: '0,00',
        },
      ]);
    }
  }, [invoiceDetail, isOpen, activeSeller]);

  // Realaus laiko eilučių ir sumų skaičiavimas
  const calculatedItems = items.map((it) => {
    let qtyMicros: number | null = null;
    let quantityError: string | null = null;
    try {
      const isTime = it.unit.toLowerCase().startsWith('val') || it.unit.toLowerCase() === 'h' || it.unit.toLowerCase() === 'h.';
      qtyMicros = isTime ? parseTimeQuantityMicros(it.quantityStr) : parseQuantityMicros(it.quantityStr);
    } catch (error) {
      quantityError = error instanceof Error ? error.message : 'Neteisingas kiekis';
    }

    let priceCents: number | null = null;
    let priceError: string | null = null;
    try {
      priceCents = parseMoneyCents(it.unitPriceStr);
    } catch (error) {
      priceError = error instanceof Error ? error.message : 'Neteisinga kaina';
    }

    return {
      calc: qtyMicros === null || priceCents === null ? null : calculateLine(qtyMicros, priceCents),
      quantityError,
      priceError,
    };
  });

  const hasItemErrors = calculatedItems.some((item) => item.quantityError || item.priceError);
  const totals = calculateDocumentTotals(calculatedItems.flatMap((item) => (item.calc ? [item.calc] : [])));

  const handleAddItem = () => {
    setItems((prev) => [
      ...prev,
      {
        description: '',
        unit: 'vnt.',
        quantityStr: '1',
        unitPriceStr: '0,00',
      },
    ]);
  };

  const handleRemoveItem = (index: number) => {
    if (items.length <= 1) {
      toast.error('Klaida', 'Sąskaitoje privalo būti bent viena eilutė');
      return;
    }
    setItems((prev) => prev.filter((_, idx) => idx !== index));
  };

  const updateItem = (index: number, field: keyof EditableItem, value: any) => {
    setItems((prev) => {
      const next = [...prev];
      const currentItem = { ...next[index], [field]: value };

      if (field === 'unit') {
        const wasTime = next[index].unit.toLowerCase().startsWith('val') || next[index].unit.toLowerCase() === 'h' || next[index].unit.toLowerCase() === 'h.';
        const isTime = typeof value === 'string' && (value.toLowerCase().startsWith('val') || value.toLowerCase() === 'h' || value.toLowerCase() === 'h.');
        if (isTime && !wasTime) {
          try {
            currentItem.quantityStr = formatTimeQuantity(parseQuantityMicros(currentItem.quantityStr));
          } catch (_) {}
        } else if (!isTime && wasTime) {
          try {
            currentItem.quantityStr = formatQuantity(parseTimeQuantityMicros(currentItem.quantityStr));
          } catch (_) {}
        }
      }
      
      // Jei keičiamas vienetas į laiko ("val.", "h") ir kaina yra nulinė (arba tuščia), 
      // automatiškai įrašome numatytąjį valandinį įkainį, jei toks nustatytas.
      if (field === 'unit' && activeSeller?.defaultHourlyRateCents != null) {
        const isTime = typeof value === 'string' && (value.toLowerCase().startsWith('val') || value.toLowerCase() === 'h' || value.toLowerCase() === 'h.');
        if (isTime) {
          const currentPrice = currentItem.unitPriceStr.trim();
          if (currentPrice === '' || currentPrice === '0' || currentPrice === '0,00' || currentPrice === '0.00') {
            currentItem.unitPriceStr = (activeSeller.defaultHourlyRateCents / 100).toFixed(2).replace('.', ',');
          }
        }
      }
      
      next[index] = currentItem;
      return next;
    });
  };

  const buildSaveRequest = () => {
    if (!activeSeller) throw new Error('Nėra aktyvaus pardavėjo');
    if (!clientId) throw new Error('Nepasirinktas pirkėjas');
    if (hasItemErrors) throw new Error('Pataisykite neteisingus kiekio ir kainos laukus');

    const itemInputs: InvoiceItemInput[] = items.map((it, idx) => {
      const calc = calculatedItems[idx].calc;
      if (!calc) throw new Error('Pataisykite neteisingus kiekio ir kainos laukus');
      return {
        id: it.id || null,
        description: it.description.trim() || 'Paslaugos / Prekės',
        unit: it.unit.trim() || 'vnt.',
        quantityMicros: calc.quantityMicros,
        unitPriceCents: calc.unitPriceCents,
      };
    });

    return {
      id: invoiceDetail?.invoice.id || null,
      sellerProfileId: activeSeller.id,
      clientId,
      seriesId: seriesId || null,
      issueDate,
      serviceDate,
      dueDate,
      notes: notes.trim() || null,
      paymentTerms: paymentTerms.trim() || null,
      items: itemInputs,
    };
  };

  const handleSaveDraft = async (silent = false) => {
    try {
      setIsSaving(true);
      const req = buildSaveRequest();
      const saved = await saveDraft(req);
      if (!silent) {
        toast.success('Išsaugota', 'Sąskaitos juodraštis sėkmingai išsaugotas');
      }
      onSaved(saved);
      return saved;
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išsaugoti juodraščio');
      return null;
    } finally {
      setIsSaving(false);
    }
  };

  const handleOpenIssueModal = async () => {
    const saved = await handleSaveDraft(true);
    if (saved) {
      setSavedDraftForIssue(saved);
      setIsIssueModalOpen(true);
    }
  };

  return (
    <>
      <Modal
        isOpen={isOpen && !isIssueModalOpen}
        onClose={onClose}
        title={invoiceDetail ? 'Redaguoti sąskaitos juodraštį' : 'Nauja sąskaita faktūra'}
        description="Pildykite sąskaitos rekvizitus ir prekių / paslaugų eilutes"
        maxWidth="4xl"
      >
        <div className="space-y-4 max-h-[80vh] overflow-y-auto pr-1">
          {/* Viršutinis blokas: Pirkėjas, Serija, Datos */}
          <div className="grid grid-cols-4 gap-3 bg-muted/20 p-3 rounded-lg border">
            <div className="space-y-1 col-span-2">
              <label className="text-xs font-semibold">Pirkėjas (Klientas) *</label>
              <Select value={clientId} onChange={(e) => setClientId(e.target.value)}>
                <option value="">-- Pasirinkite klientą --</option>
                {clients.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name} {c.code ? `(${c.code})` : ''}
                  </option>
                ))}
              </Select>
            </div>

            <div className="space-y-1 col-span-2">
              <label className="text-xs font-semibold">Dokumento serija *</label>
              <Select value={seriesId} onChange={(e) => setSeriesId(e.target.value)}>
                {series
                  .filter((s) => s.docType === 'invoice' && s.isActive)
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
                onChange={(e) => {
                  setIssueDate(e.target.value);
                  setServiceDate(e.target.value);
                  setDueDate(addDaysToDate(e.target.value, 14));
                }}
                required
              />
            </div>

            <div className="space-y-1">
              <label className="text-xs font-semibold">Suteikimo data *</label>
              <Input
                type="date"
                value={serviceDate}
                onChange={(e) => setServiceDate(e.target.value)}
                required
              />
            </div>

            <div className="space-y-1">
              <label className="text-xs font-semibold">Apmokėjimo terminas *</label>
              <Input
                type="date"
                value={dueDate}
                onChange={(e) => setDueDate(e.target.value)}
                required
              />
            </div>

            <div className="space-y-1">
              <label className="text-xs font-semibold">Apmokėjimo būdas</label>
              <Input
                value={paymentTerms}
                onChange={(e) => setPaymentTerms(e.target.value)}
                placeholder="Pavedimu"
              />
            </div>
          </div>

          {/* Eilučių redagavimo lentelė */}
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <h4 className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-1.5">
                <Calculator className="h-3.5 w-3.5 text-primary" />
                Prekių ir paslaugų sąrašas
              </h4>
              <Button variant="outline" size="sm" onClick={handleAddItem} className="h-7 text-xs">
                <Plus className="h-3 w-3 mr-1" />
                Pridėti eilutę
              </Button>
            </div>

            <div className="border rounded-md overflow-hidden bg-card">
              <table className="w-full text-xs">
                <thead className="bg-muted/50 border-b">
                  <tr>
                    <th className="p-2 text-left w-6">#</th>
                    <th className="p-2 text-left">Aprašymas *</th>
                    <th className="p-2 text-left w-24">Mato vnt.</th>
                    <th className="p-2 text-right w-28">Kiekis</th>
                    <th className="p-2 text-right w-32">Kaina (€)</th>
                    <th className="p-2 text-right w-32">Suma (€)</th>
                    <th className="p-2 text-center w-10"></th>
                  </tr>
                </thead>
                <tbody className="divide-y">
                  {items.map((item, idx) => {
                    const { calc, quantityError, priceError } = calculatedItems[idx];
                    const isTime = item.unit.toLowerCase().startsWith('val') || item.unit.toLowerCase() === 'h' || item.unit.toLowerCase() === 'h.';
                    const quantityErrorId = `invoice-item-${idx}-quantity-error`;
                    const priceErrorId = `invoice-item-${idx}-price-error`;
                    return (
                      <Fragment key={idx}>
                        <tr className="hover:bg-muted/20">
                          <td className="p-2 text-muted-foreground text-center">{idx + 1}</td>
                          <td className="p-2">
                            <Input
                              value={item.description}
                              onChange={(e) => updateItem(idx, 'description', e.target.value)}
                              placeholder="Suteiktos paslaugos ar prekės pavadinimas"
                              className="h-7"
                            />
                          </td>
                          <td className="p-2">
                            <Input
                              value={item.unit}
                              onChange={(e) => updateItem(idx, 'unit', e.target.value)}
                              placeholder="vnt."
                              className="h-7"
                            />
                          </td>
                          <td className="p-2">
                            <Input
                              value={item.quantityStr}
                              onChange={(e) => updateItem(idx, 'quantityStr', e.target.value)}
                              placeholder={isTime ? '10:44' : '1'}
                              aria-invalid={Boolean(quantityError)}
                              aria-describedby={quantityError ? quantityErrorId : undefined}
                              className="h-7 text-right font-mono aria-[invalid=true]:border-destructive"
                            />
                          </td>
                          <td className="p-2">
                            <Input
                              value={item.unitPriceStr}
                              onChange={(e) => updateItem(idx, 'unitPriceStr', e.target.value)}
                              placeholder="0,00"
                              aria-invalid={Boolean(priceError)}
                              aria-describedby={priceError ? priceErrorId : undefined}
                              className="h-7 text-right font-mono aria-[invalid=true]:border-destructive"
                            />
                          </td>
                          <td className="p-2 text-right font-mono font-semibold">
                            {calc ? formatMoneyEur(calc.totalCents) : '—'}
                          </td>
                          <td className="p-2 text-center">
                            <Button
                              variant="ghost"
                              size="icon-sm"
                              onClick={() => handleRemoveItem(idx)}
                              className="text-muted-foreground hover:text-destructive h-6 w-6"
                            >
                              <Trash2 className="h-3.5 w-3.5" />
                            </Button>
                          </td>
                        </tr>
                        {(quantityError || priceError || isTime) && (
                          <tr className="bg-muted/20 text-[10px]">
                            <td />
                            <td colSpan={2} />
                            <td className="px-2 pb-2 text-right">
                              {quantityError ? (
                                <p id={quantityErrorId} className="text-destructive">{quantityError}</p>
                              ) : isTime ? (
                                <p className="text-muted-foreground">Formatas: HH:MM</p>
                              ) : null}
                            </td>
                            <td className="px-2 pb-2 text-right">
                              {priceError && <p id={priceErrorId} className="text-destructive">{priceError}</p>}
                            </td>
                            <td colSpan={2} />
                          </tr>
                        )}
                      </Fragment>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </div>

          {/* Apatinis blokas: Pastabos kairėje, Sumos dešinėje */}
          <div className="grid grid-cols-2 gap-4 items-start pt-2">
            <div className="space-y-1">
              <label className="text-xs font-semibold">Pastabos</label>
              <Textarea
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
                placeholder="Papildoma informacija apie sąskaitą..."
                rows={3}
              />
            </div>

            {/* Sumų suvestinės kortelė */}
            <div className="rounded-lg border bg-muted/40 p-3 space-y-1.5 text-xs font-medium">
              <div className="flex justify-between text-sm font-bold pt-1">
                <span>BENDRA MOKĖTINA SUMA:</span>
                <span className="font-mono text-primary text-base">
                  {hasItemErrors ? '—' : formatMoneyEur(totals.totalCents)}
                </span>
              </div>
            </div>
          </div>
        </div>

        {/* Veiksmų mygtukai */}
        <div className="flex items-center justify-between pt-4 border-t border-border mt-4">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            Uždaryti
          </Button>

          <div className="flex items-center gap-2">
            <Button
              type="button"
              variant="secondary"
              size="sm"
              onClick={() => handleSaveDraft(false)}
              disabled={isSaving || hasItemErrors}
            >
              {isSaving ? 'Saugoma...' : 'Išsaugoti juodraštį'}
            </Button>
            <Button
              type="button"
              variant="success"
              size="sm"
              onClick={handleOpenIssueModal}
              disabled={isSaving || items.length === 0 || hasItemErrors}
            >
              <CheckCircle className="h-4 w-4 mr-1.5" />
              Išrašyti sąskaitą (Issue)
            </Button>
          </div>
        </div>
      </Modal>

      {/* Galutinio išrašymo patvirtinimo modalas */}
      {isIssueModalOpen && savedDraftForIssue && (
        <IssueConfirmModal
          isOpen={isIssueModalOpen}
          invoiceDetail={savedDraftForIssue}
          onClose={() => setIsIssueModalOpen(false)}
          onIssued={(issuedDetail) => {
            setIsIssueModalOpen(false);
            onSaved(issuedDetail);
            onClose();
          }}
        />
      )}
    </>
  );
}
