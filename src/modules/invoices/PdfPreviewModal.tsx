import { useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { getInvoicePdfBytes, saveInvoicePdfToPath } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import { Download, RefreshCw } from 'lucide-react';
import { save } from '@tauri-apps/plugin-dialog';

interface PdfPreviewModalProps {
  isOpen: boolean;
  invoiceId: string;
  fullNumber?: string | null;
  onClose: () => void;
}

export function PdfPreviewModal({
  isOpen,
  invoiceId,
  fullNumber,
  onClose,
}: PdfPreviewModalProps) {
  const toast = useToast();
  const [blobUrl, setBlobUrl] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);

  const loadPdf = async () => {
    try {
      setIsLoading(true);
      const bytes = await getInvoicePdfBytes(invoiceId);
      const uint8Array = new Uint8Array(bytes);
      const blob = new Blob([uint8Array], { type: 'application/pdf' });
      const url = URL.createObjectURL(blob);
      setBlobUrl(url);
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sugeneruoti PDF');
    } finally {
      setIsLoading(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      loadPdf();
    }
    return () => {
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
        setBlobUrl(null);
      }
    };
  }, [isOpen, invoiceId]);

  const handleSaveToDisk = async () => {
    try {
      const defaultFilename = `Saskaita_${fullNumber || invoiceId}.pdf`;
      const targetPath = await save({
        filters: [{ name: 'PDF Dokumentas', extensions: ['pdf'] }],
        defaultPath: defaultFilename,
      });

      if (targetPath) {
        await saveInvoicePdfToPath(invoiceId, targetPath);
        toast.success('Išsaugota', `PDF dokumentas išsaugotas: ${targetPath}`);
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išsaugoti PDF');
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title={`PDF Peržiūra: ${fullNumber || 'Sąskaita faktūra'}`}
      description="Deterministinis PDF dokumento atvaizdavimas su integruotu šriftu"
      maxWidth="4xl"
    >
      <div className="space-y-3">
        {/* Veiksmų juosta */}
        <div className="flex items-center justify-between bg-muted/40 p-2 rounded-md border">
          <div className="text-xs text-muted-foreground">
            {isLoading ? 'Generuojamas PDF...' : 'Paruošta peržiūrai ir spausdinimui'}
          </div>

          <div className="flex items-center gap-2">
            <Button variant="outline" size="sm" onClick={loadPdf} disabled={isLoading}>
              <RefreshCw className={`h-3.5 w-3.5 mr-1.5 ${isLoading ? 'animate-spin' : ''}`} />
              Atnaujinti
            </Button>
            <Button size="sm" onClick={handleSaveToDisk} disabled={isLoading || !blobUrl}>
              <Download className="h-3.5 w-3.5 mr-1.5" />
              Išsaugoti PDF į diską
            </Button>
          </div>
        </div>

        {/* PDF peržiūros rėmelis */}
        <div className="h-[65vh] w-full rounded-lg border bg-neutral-100 dark:bg-neutral-900 overflow-hidden flex items-center justify-center">
          {isLoading ? (
            <div className="text-xs text-muted-foreground flex items-center gap-2">
              <RefreshCw className="h-4 w-4 animate-spin text-primary" />
              Kraunamas dokumento PDF...
            </div>
          ) : blobUrl ? (
            <iframe
              src={`${blobUrl}#toolbar=1&navpanes=0`}
              className="h-full w-full border-0"
              title="PDF Preview"
            />
          ) : (
            <div className="text-xs text-destructive">Nepavyko atvaizduoti PDF</div>
          )}
        </div>
      </div>
    </Modal>
  );
}
