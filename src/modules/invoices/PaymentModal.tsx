import React, { useState } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { InvoiceDetail } from '@/bindings/api';
import { recordPayment } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import { formatMoneyEur, parseMoneyCents } from '@/lib/money';
import { getTodayDateString } from '@/lib/date';
import { DollarSign } from 'lucide-react';

interface PaymentModalProps {
  isOpen: boolean;
  invoiceDetail: InvoiceDetail;
  onClose: () => void;
  onSaved: () => void;
}

export function PaymentModal({
  isOpen,
  invoiceDetail,
  onClose,
  onSaved,
}: PaymentModalProps) {
  const toast = useToast();
  const [isSaving, setIsSaving] = useState(false);

  // Apskaičiuojame likusią neapmokėtą sumą
  const creditedCents = invoiceDetail.creditNotes.reduce((sum, c) => sum + Math.abs(c.totalCents), 0);
  const effectiveTotal = invoiceDetail.invoice.totalCents - creditedCents;
  const remainingCents = Math.max(0, effectiveTotal - invoiceDetail.invoice.paidCents);

  const [amountStr, setAmountStr] = useState((remainingCents / 100).toFixed(2).replace('.', ','));
  const [paymentDate, setPaymentDate] = useState(getTodayDateString());
  const [paymentMethod, setPaymentMethod] = useState<'bank_transfer' | 'cash' | 'card' | 'other'>('bank_transfer');
  const [referenceNumber, setReferenceNumber] = useState('');
  const [notes, setNotes] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    let amountCents = 0;
    try {
      amountCents = parseMoneyCents(amountStr);
    } catch (_) {
      toast.error('Klaida', 'Neteisingas mokėjimo sumos formatas');
      return;
    }

    if (amountCents <= 0) {
      toast.error('Klaida', 'Mokėjimo suma privalo būti didesnė už 0');
      return;
    }

    if (amountCents > remainingCents) {
      toast.error('Klaida', `Mokėjimo suma (${formatMoneyEur(amountCents)}) viršija neapmokėtą sąskaitos likutį (${formatMoneyEur(remainingCents)})`);
      return;
    }

    try {
      setIsSaving(true);
      await recordPayment({
        invoiceId: invoiceDetail.invoice.id,
        amountCents,
        paymentDate,
        paymentMethod,
        referenceNumber: referenceNumber.trim() || null,
        notes: notes.trim() || null,
      });

      toast.success('Mokėjimas užregistruotas', `Gauta: ${formatMoneyEur(amountCents)}`);
      onSaved();
      onClose();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko užregistruoti mokėjimo');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="Registruoti gautą apmokėjimą"
      description={`Sąskaita ${invoiceDetail.invoice.fullNumber || ''}`}
      maxWidth="md"
    >
      <form onSubmit={handleSubmit} className="space-y-3">
        <div className="rounded-lg border bg-muted/30 p-3 space-y-1 text-xs">
          <div className="flex justify-between text-muted-foreground">
            <span>Bendra sąskaitos suma:</span>
            <span className="font-mono text-foreground">{formatMoneyEur(invoiceDetail.invoice.totalCents)}</span>
          </div>
          {creditedCents > 0 && (
            <div className="flex justify-between text-muted-foreground">
              <span>Kredituota suma:</span>
              <span className="font-mono text-foreground">-{formatMoneyEur(creditedCents)}</span>
            </div>
          )}
          <div className="flex justify-between text-muted-foreground">
            <span>Jau apmokėta:</span>
            <span className="font-mono text-emerald-600 dark:text-emerald-400 font-semibold">
              {formatMoneyEur(invoiceDetail.invoice.paidCents)}
            </span>
          </div>
          <div className="flex justify-between text-sm font-bold pt-1 border-t border-border">
            <span>Neapmokėtas likutis:</span>
            <span className="font-mono text-primary">{formatMoneyEur(remainingCents)}</span>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs font-semibold">Mokėjimo suma (€) *</label>
            <Input
              value={amountStr}
              onChange={(e) => setAmountStr(e.target.value)}
              placeholder="0,00"
              required
              className="font-mono text-sm font-semibold"
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Mokėjimo data *</label>
            <Input
              type="date"
              value={paymentDate}
              onChange={(e) => setPaymentDate(e.target.value)}
              required
            />
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs font-semibold">Atsiskaitymo būdas</label>
            <Select
              value={paymentMethod}
              onChange={(e) => setPaymentMethod(e.target.value as any)}
            >
              <option value="bank_transfer">Bankinis pavedimas</option>
              <option value="cash">Grynieji pinigai</option>
              <option value="card">Mokėjimo kortelė</option>
              <option value="other">Kitas būdas</option>
            </Select>
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Mokėjimo / Pavedimo Nr.</label>
            <Input
              value={referenceNumber}
              onChange={(e) => setReferenceNumber(e.target.value)}
              placeholder="Pvz.: MP-2026-001"
            />
          </div>
        </div>

        <div className="space-y-1">
          <label className="text-xs font-semibold">Pastabos</label>
          <Textarea
            value={notes}
            onChange={(e) => setNotes(e.target.value)}
            placeholder="Papildoma informacija apie mokėjimą..."
            rows={2}
          />
        </div>

        <div className="flex justify-end gap-2 pt-3 border-t border-border">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            Atšaukti
          </Button>
          <Button type="submit" variant="success" size="sm" disabled={isSaving || remainingCents <= 0}>
            <DollarSign className="h-4 w-4 mr-1.5" />
            {isSaving ? 'Registruojama...' : 'Užregistruoti apmokėjimą'}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
