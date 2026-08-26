import { useState } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Alert, AlertTitle, AlertDescription } from '@/components/ui/alert';
import { InvoiceDetail } from '@/bindings/api';
import { issueInvoice } from '@/lib/ipc';
import { useSeller } from '@/app/providers';
import { useToast } from '@/components/ui/toast';
import { formatMoneyEur } from '@/lib/money';
import { AlertTriangle, CheckCircle } from 'lucide-react';

interface IssueConfirmModalProps {
  isOpen: boolean;
  invoiceDetail: InvoiceDetail;
  onClose: () => void;
  onIssued: (detail: InvoiceDetail) => void;
}

export function IssueConfirmModal({
  isOpen,
  invoiceDetail,
  onClose,
  onIssued,
}: IssueConfirmModalProps) {
  const toast = useToast();
  const { series, refreshTaxAndSeries } = useSeller();
  const [isIssuing, setIsIssuing] = useState(false);

  const selectedSeries = series.find(
    (s) => s.id === invoiceDetail.invoice.seriesId
  ) || series.find((s) => s.docType === 'invoice' && s.isActive) || series[0];

  const handleConfirm = async () => {
    if (!selectedSeries) {
      toast.error('Klaida', 'Nepasirinkta dokumentų serija');
      return;
    }

    try {
      setIsIssuing(true);
      const issued = await issueInvoice(invoiceDetail.invoice.id, selectedSeries.id);
      toast.success(
        'Sąskaita sėkmingai išrašyta!',
        `Priskirtas numeris: ${issued.invoice.fullNumber}`
      );
      await refreshTaxAndSeries();
      onIssued(issued);
    } catch (err: any) {
      toast.error('Išrašymo klaida', err?.message || 'Nepavyko išleisti sąskaitos');
    } finally {
      setIsIssuing(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="Sąskaitos faktūros išrašymo patvirtinimas"
      description="Patikrinkite rekvizitus prieš galutinį dokumento registravimą"
      maxWidth="md"
    >
      <div className="space-y-4">
        {/* Įspėjimas apie nekintamumą */}
        <Alert variant="warning">
          <AlertTriangle className="h-4 w-4" />
          <AlertTitle className="text-xs font-bold">Nekintamas apskaitos dokumentas</AlertTitle>
          <AlertDescription className="text-[11px] mt-1">
            Išrašius sąskaitą faktūrą, jai bus suteiktas unikalus serijos numeris ir sukurtas
            nekintamas snapshot'as. Pagal LR buhalterinės apskaitos įstatymą dokumento nebegalėsite
            redaguoti ar trinti.
          </AlertDescription>
        </Alert>

        {/* Duomenų suvestinė */}
        <div className="rounded-lg border bg-muted/20 p-3 space-y-2 text-xs">
          <div className="flex justify-between">
            <span className="text-muted-foreground">Pirkėjas:</span>
            <span className="font-semibold">{invoiceDetail.client?.name || '-'}</span>
          </div>

          <div className="flex justify-between">
            <span className="text-muted-foreground">Serija ir numatomas Nr.:</span>
            <span className="font-mono font-bold text-primary">
              {selectedSeries ? `${selectedSeries.series}-${String(selectedSeries.nextNumber).padStart(Number(selectedSeries.digitCount), '0')}` : '-'}
            </span>
          </div>

          <div className="flex justify-between">
            <span className="text-muted-foreground">Išrašymo data:</span>
            <span className="font-mono">{invoiceDetail.invoice.issueDate}</span>
          </div>

          <div className="flex justify-between">
            <span className="text-muted-foreground">Apmokėjimo terminas:</span>
            <span className="font-mono">{invoiceDetail.invoice.dueDate}</span>
          </div>

          <div className="flex justify-between">
            <span className="text-muted-foreground">Eilučių skaičius:</span>
            <span>{invoiceDetail.items.length} vnt.</span>
          </div>

          <div className="flex justify-between text-sm font-bold pt-2 border-t border-border">
            <span>Galutinė mokėtina suma:</span>
            <span className="font-mono text-primary">
              {formatMoneyEur(invoiceDetail.invoice.totalCents)}
            </span>
          </div>
        </div>

        {/* Mygtukai */}
        <div className="flex items-center justify-end gap-2 pt-2 border-t border-border">
          <Button variant="outline" size="sm" onClick={onClose} disabled={isIssuing}>
            Grįžti į redagavimą
          </Button>
          <Button
            variant="success"
            size="sm"
            onClick={handleConfirm}
            disabled={isIssuing || !selectedSeries}
          >
            <CheckCircle className="h-4 w-4 mr-1.5" />
            {isIssuing ? 'Išrašoma...' : 'Patvirtinti ir Išrašyti'}
          </Button>
        </div>
      </div>
    </Modal>
  );
}
