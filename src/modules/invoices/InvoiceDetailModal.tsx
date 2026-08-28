import { useState } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Textarea } from '@/components/ui/textarea';
import { InvoiceDetail, Payment } from '@/bindings/api';
import { formatMoneyEur, formatQuantity, formatTimeQuantity } from '@/lib/money';
import { reversePayment } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import {
  FileMinus,
  DollarSign,
  Copy,
  RotateCcw,
  Eye,
  Building,
  User,
  Plus,
} from 'lucide-react';
import { PdfPreviewModal } from './PdfPreviewModal';
import { PaymentModal } from './PaymentModal';
import { CreditNoteModal } from './CreditNoteModal';

interface InvoiceDetailModalProps {
  isOpen: boolean;
  invoiceDetail: InvoiceDetail;
  onClose: () => void;
  onRefresh: () => void;
  onDuplicateToDraft: (detail: InvoiceDetail) => void;
}

const isTimeUnit = (unit: string) => {
  const normalized = unit.trim().toLowerCase();
  return normalized.startsWith('val') || normalized === 'h' || normalized === 'h.';
};

export function InvoiceDetailModal({
  isOpen,
  invoiceDetail,
  onClose,
  onRefresh,
  onDuplicateToDraft,
}: InvoiceDetailModalProps) {
  const toast = useToast();
  const [isPdfOpen, setIsPdfOpen] = useState(false);
  const [isPaymentOpen, setIsPaymentOpen] = useState(false);
  const [isCreditOpen, setIsCreditOpen] = useState(false);
  const [reversingPaymentId, setReversingPaymentId] = useState<string | null>(null);
  const [paymentToReverse, setPaymentToReverse] = useState<Payment | null>(null);
  const [reversalReason, setReversalReason] = useState('');

  const inv = invoiceDetail.invoice;
  const isIssued = inv.status === 'issued';
  const isCreditNote = inv.kind === 'credit_note';

  const creditedCents = invoiceDetail.creditNotes.reduce(
    (sum, c) => sum + Math.abs(c.totalCents),
    0
  );
  const effectiveTotal = inv.totalCents - creditedCents;
  const remainingCents = Math.max(0, effectiveTotal - inv.paidCents);

  const handleReversePayment = async () => {
    if (!paymentToReverse || !reversalReason.trim()) return;

    const p = paymentToReverse;
    const reason = reversalReason.trim();

    try {
      setReversingPaymentId(p.id);
      await reversePayment({ paymentId: p.id, reason });
      toast.success('Mokėjimas atšauktas', `Atliktas reversas sumai: -${formatMoneyEur(p.amountCents)}`);
      setPaymentToReverse(null);
      setReversalReason('');
      onRefresh();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko atšaukti mokėjimo');
    } finally {
      setReversingPaymentId(null);
    }
  };

  const getStatusBadge = () => {
    if (inv.status === 'draft') {
      return <Badge variant="muted">Juodraštis</Badge>;
    }
    if (isCreditNote) {
      return <Badge variant="destructive">Kreditinė sąskaita</Badge>;
    }
    switch (inv.paymentStatus) {
      case 'paid':
        return <Badge variant="success">Apmokėta</Badge>;
      case 'partial':
        return <Badge variant="warning">Dalinai apmokėta</Badge>;
      case 'overdue':
        return <Badge variant="destructive">Pradelsta</Badge>;
      case 'credited':
        return <Badge variant="muted">Kredituota</Badge>;
      default:
        return <Badge variant="outline">Neapmokėta</Badge>;
    }
  };

  return (
    <>
      <Modal
        isOpen={isOpen && !isPdfOpen && !isPaymentOpen && !isCreditOpen && !paymentToReverse}
        onClose={onClose}
        title={inv.fullNumber || (isCreditNote ? 'Kreditinė sąskaita' : 'Sąskaitos juodraštis')}
        maxWidth="4xl"
      >
        <div className="space-y-4 max-h-[80vh] overflow-y-auto pr-1">
          {/* Viršutinis statuso ir veiksmų skydelis */}
          <div className="flex items-center justify-between bg-card p-3 rounded-lg border">
            <div className="flex items-center gap-2.5">
              {getStatusBadge()}
            </div>

            <div className="flex items-center gap-1.5">
              {isIssued && (
                <Button size="sm" variant="outline" onClick={() => setIsPdfOpen(true)}>
                  <Eye className="h-3.5 w-3.5 mr-1.5 text-primary" />
                  Peržiūrėti PDF
                </Button>
              )}

              {isIssued && !isCreditNote && remainingCents > 0 && (
                <Button size="sm" variant="success" onClick={() => setIsPaymentOpen(true)}>
                  <DollarSign className="h-3.5 w-3.5 mr-1" />
                  Registruoti apmokėjimą
                </Button>
              )}

              {isIssued && !isCreditNote && (
                <Button size="sm" variant="outline" onClick={() => setIsCreditOpen(true)}>
                  <FileMinus className="h-3.5 w-3.5 mr-1 text-destructive" />
                  Kreditinė sąskaita
                </Button>
              )}

              <Button
                size="sm"
                variant="secondary"
                onClick={() => {
                  onDuplicateToDraft(invoiceDetail);
                  onClose();
                }}
                title="Kopijuoti duomenis į naują juodraštį"
              >
                <Copy className="h-3.5 w-3.5 mr-1" />
                Dubliuoti
              </Button>
            </div>
          </div>

          {/* Pardavėjo ir Pirkėjo duomenų kortelės */}
          <div className="grid grid-cols-2 gap-3 text-xs">
            <div className="rounded-lg border bg-muted/20 p-3 space-y-1.5">
              <div className="font-bold text-muted-foreground flex items-center gap-1.5 uppercase tracking-wider text-[10px]">
                <Building className="h-3.5 w-3.5 text-primary" />
                Pardavėjas
              </div>
              <div className="font-bold text-foreground text-sm">
                {invoiceDetail.seller?.name || '-'}
              </div>
              <div className="text-muted-foreground">Kodas / IV pažyma: {invoiceDetail.seller?.code || '-'}</div>
              <div className="text-muted-foreground">{invoiceDetail.seller?.address}</div>
              <div className="font-mono pt-1 text-foreground font-semibold">
                IBAN: {invoiceDetail.seller?.iban} ({invoiceDetail.seller?.bankName})
              </div>
            </div>

            <div className="rounded-lg border bg-muted/20 p-3 space-y-1.5">
              <div className="font-bold text-muted-foreground flex items-center gap-1.5 uppercase tracking-wider text-[10px]">
                <User className="h-3.5 w-3.5 text-primary" />
                Pirkėjas
              </div>
              <div className="font-bold text-foreground text-sm">
                {invoiceDetail.client?.name || '-'}
              </div>
              {invoiceDetail.client?.code && (
                <div className="text-muted-foreground">Kodas: {invoiceDetail.client.code}</div>
              )}
              <div className="text-muted-foreground">{invoiceDetail.client?.address}</div>
              {invoiceDetail.client?.email && (
                <div className="text-muted-foreground">El. p.: {invoiceDetail.client.email}</div>
              )}
            </div>
          </div>

          {/* Datos ir terminai */}
          <div className="grid grid-cols-3 gap-3 p-2.5 rounded-lg border bg-card text-xs">
            <div>
              <span className="text-muted-foreground">Išrašymo data:</span>{' '}
              <span className="font-mono font-semibold">{inv.issueDate}</span>
            </div>
            <div>
              <span className="text-muted-foreground">Paslaugos data:</span>{' '}
              <span className="font-mono font-semibold">{inv.serviceDate}</span>
            </div>
            <div>
              <span className="text-muted-foreground">Apmokėti iki:</span>{' '}
              <span className="font-mono font-semibold text-primary">{inv.dueDate}</span>
            </div>
          </div>

          {/* Prekių / Paslaugų eilučių lentelė */}
          <div className="space-y-1.5">
            <div className="text-xs font-bold uppercase text-muted-foreground">Eilutės</div>
            <div className="border rounded-md overflow-hidden bg-card">
              <table className="w-full text-xs">
                <thead className="bg-muted/50 border-b">
                  <tr>
                    <th className="p-2 text-left w-6">#</th>
                    <th className="p-2 text-left">Pavadinimas</th>
                    <th className="p-2 text-left w-20">Vnt.</th>
                    <th className="p-2 text-right w-24">Kiekis</th>
                    <th className="p-2 text-right w-28">Kaina</th>
                    <th className="p-2 text-right w-28">Suma</th>
                  </tr>
                </thead>
                <tbody className="divide-y">
                  {invoiceDetail.items.map((it) => (
                    <tr key={it.id}>
                      <td className="p-2 text-muted-foreground">{it.position}</td>
                      <td className="p-2 font-medium">{it.description}</td>
                      <td className="p-2 text-muted-foreground">{it.unit}</td>
                      <td className="p-2 text-right font-mono">
                        {isTimeUnit(it.unit) ? formatTimeQuantity(it.quantityMicros) : formatQuantity(it.quantityMicros)}
                      </td>
                      <td className="p-2 text-right font-mono">{formatMoneyEur(it.unitPriceCents)}</td>
                      <td className="p-2 text-right font-mono font-semibold">{formatMoneyEur(it.totalCents)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>

          {/* Sumų suvestinė */}
          <div className="grid grid-cols-2 gap-4 items-start">
            <div className="space-y-2 text-xs">
              {inv.notes && (
                <div className="p-2.5 rounded-lg border bg-muted/20">
                  <div className="font-semibold text-muted-foreground">Pastabos:</div>
                  <div className="mt-0.5">{inv.notes}</div>
                </div>
              )}
            </div>

            <div className="rounded-lg border bg-card p-3 space-y-1.5 text-xs font-medium">
              <div className="flex justify-between text-sm font-bold">
                <span>Bendra suma:</span>
                <span className="font-mono text-primary text-base">{formatMoneyEur(inv.totalCents)}</span>
              </div>

              {isIssued && (
                <div className="pt-2 border-t border-border space-y-1">
                  <div className="flex justify-between text-muted-foreground">
                    <span>Apmokėta suma:</span>
                    <span className="font-mono text-emerald-600 font-semibold">
                      {formatMoneyEur(inv.paidCents)}
                    </span>
                  </div>
                  {creditedCents > 0 && (
                    <div className="flex justify-between text-muted-foreground">
                      <span>Kredituota:</span>
                      <span className="font-mono text-destructive font-semibold">
                        -{formatMoneyEur(creditedCents)}
                      </span>
                    </div>
                  )}
                  <div className="flex justify-between text-xs font-bold pt-1 text-foreground">
                    <span>Likutis apmokėjimui:</span>
                    <span className="font-mono text-primary">{formatMoneyEur(remainingCents)}</span>
                  </div>
                </div>
              )}
            </div>
          </div>

          {/* Mokėjimų registras (Payments ledger) */}
          {isIssued && (
            <div className="space-y-1.5 pt-2 border-t border-border">
              <div className="flex items-center justify-between">
                <span className="text-xs font-bold uppercase text-muted-foreground">
                  Mokėjimų žurnalas (Ledger)
                </span>
                {remainingCents > 0 && (
                  <Button size="sm" variant="outline" onClick={() => setIsPaymentOpen(true)} className="h-6 text-xs">
                    <Plus className="h-3 w-3 mr-1" />
                    Registruoti mokėjimą
                  </Button>
                )}
              </div>

              {invoiceDetail.payments.length === 0 ? (
                <div className="text-xs text-muted-foreground italic p-2 border rounded-md bg-muted/10">
                  Mokėjimų dar neregistruota.
                </div>
              ) : (
                <div className="border rounded-md overflow-hidden bg-card">
                  <table className="w-full text-xs">
                    <thead className="bg-muted/50 border-b">
                      <tr>
                        <th className="p-2 text-left">Data</th>
                        <th className="p-2 text-left">Būdas</th>
                        <th className="p-2 text-left">Nuoroda / Paskirtis</th>
                        <th className="p-2 text-right">Suma</th>
                        <th className="p-2 text-center w-20">Veiksmas</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y">
                      {invoiceDetail.payments.map((p) => {
                        const isReversal = p.amountCents < 0 || !!p.reversalOfPaymentId;
                        return (
                          <tr key={p.id} className={isReversal ? 'bg-muted/30 text-muted-foreground' : ''}>
                            <td className="p-2 font-mono">{p.paymentDate}</td>
                            <td className="p-2">
                              {p.paymentMethod === 'bank_transfer'
                                ? 'Pavedimas'
                                : p.paymentMethod === 'cash'
                                ? 'Grynieji'
                                : p.paymentMethod === 'card'
                                ? 'Kortelė'
                                : 'Kita'}
                            </td>
                            <td className="p-2">
                              {p.referenceNumber && (
                                <span className="font-mono font-semibold mr-1">{p.referenceNumber}</span>
                              )}
                              {p.notes && <span className="text-muted-foreground">{p.notes}</span>}
                            </td>
                            <td
                              className={`p-2 text-right font-mono font-bold ${
                                isReversal ? 'text-destructive' : 'text-emerald-600 dark:text-emerald-400'
                              }`}
                            >
                              {formatMoneyEur(p.amountCents)}
                            </td>
                            <td className="p-2 text-center">
                              {!isReversal && !invoiceDetail.payments.some((x) => x.reversalOfPaymentId === p.id) && (
                                <Button
                                  variant="ghost"
                                  size="sm"
                                  onClick={() => {
                                    setPaymentToReverse(p);
                                    setReversalReason('');
                                  }}
                                  disabled={reversingPaymentId === p.id}
                                  className="h-6 text-[10px] text-muted-foreground hover:text-destructive"
                                >
                                  <RotateCcw className="h-3 w-3 mr-1" />
                                  Atšaukti
                                </Button>
                              )}
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          )}

          {/* Susieta kreditinė sąskaita (jei yra) */}
          {invoiceDetail.creditNotes.length > 0 && (
            <div className="space-y-1.5 pt-2 border-t border-border">
              <span className="text-xs font-bold uppercase text-destructive">
                Išrašytos kreditinės sąskaitos
              </span>
              <div className="divide-y border rounded-md bg-card p-2 text-xs">
                {invoiceDetail.creditNotes.map((cn) => (
                  <div key={cn.id} className="flex justify-between items-center py-1 font-mono">
                    <span className="font-bold text-destructive">{cn.fullNumber}</span>
                    <span className="text-muted-foreground">{cn.issueDate}</span>
                    <span className="font-bold text-destructive">{formatMoneyEur(cn.totalCents)}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        <div className="flex justify-end pt-3 border-t border-border mt-4">
          <Button variant="outline" size="sm" onClick={onClose}>
            Uždaryti
          </Button>
        </div>
      </Modal>

      <Modal
        isOpen={isOpen && !!paymentToReverse}
        onClose={() => {
          setPaymentToReverse(null);
          setReversalReason('');
        }}
        title="Atšaukti mokėjimą"
        description="Įrašykite mokėjimo reverso priežastį."
        maxWidth="sm"
      >
        <form
          onSubmit={(event) => {
            event.preventDefault();
            void handleReversePayment();
          }}
          className="space-y-3"
        >
          <div className="space-y-1.5">
            <label htmlFor="payment-reversal-reason" className="text-xs font-semibold">
              Priežastis <span className="text-destructive">*</span>
            </label>
            <Textarea
              id="payment-reversal-reason"
              value={reversalReason}
              onChange={(event) => setReversalReason(event.target.value)}
              placeholder="Pvz., klaidingas pavedimas"
              autoFocus
              required
              disabled={!!reversingPaymentId}
            />
          </div>
          <div className="flex justify-end gap-2 pt-2 border-t border-border">
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => {
                setPaymentToReverse(null);
                setReversalReason('');
              }}
              disabled={!!reversingPaymentId}
            >
              Atšaukti
            </Button>
            <Button
              type="submit"
              variant="destructive"
              size="sm"
              disabled={!reversalReason.trim() || !!reversingPaymentId}
            >
              {reversingPaymentId ? 'Atšaukiama...' : 'Patvirtinti reversą'}
            </Button>
          </div>
        </form>
      </Modal>

      {/* PDF peržiūra */}
      {isPdfOpen && (
        <PdfPreviewModal
          isOpen={isPdfOpen}
          invoiceId={inv.id}
          fullNumber={inv.fullNumber}
          onClose={() => setIsPdfOpen(false)}
        />
      )}

      {/* Mokėjimo registravimas */}
      {isPaymentOpen && (
        <PaymentModal
          isOpen={isPaymentOpen}
          invoiceDetail={invoiceDetail}
          onClose={() => setIsPaymentOpen(false)}
          onSaved={onRefresh}
        />
      )}

      {/* Kreditinės sąskaitos išrašymas */}
      {isCreditOpen && (
        <CreditNoteModal
          isOpen={isCreditOpen}
          invoiceDetail={invoiceDetail}
          onClose={() => setIsCreditOpen(false)}
          onSaved={onRefresh}
        />
      )}
    </>
  );
}
