import { useEffect, useRef, useState } from 'react';
import type { PDFDocumentLoadingTask, PDFDocumentProxy, RenderTask } from 'pdfjs-dist';
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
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

function PdfPage({ document, pageNumber }: { document: PDFDocumentProxy; pageNumber: number }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let renderTask: RenderTask | undefined;
    let cancelled = false;

    const renderPage = async () => {
      const page = await document.getPage(pageNumber);
      if (cancelled || !canvasRef.current) return;

      const pixelRatio = window.devicePixelRatio || 1;
      const viewport = page.getViewport({ scale: 1.25 * pixelRatio });
      const canvas = canvasRef.current;
      canvas.width = viewport.width;
      canvas.height = viewport.height;
      canvas.style.width = `${viewport.width / pixelRatio}px`;
      canvas.style.height = `${viewport.height / pixelRatio}px`;

      renderTask = page.render({ canvas, viewport });
      await renderTask.promise;
    };

    renderPage().catch((error) => {
      if (!cancelled) console.error('Nepavyko atvaizduoti PDF puslapio:', error);
    });

    return () => {
      cancelled = true;
      renderTask?.cancel();
    };
  }, [document, pageNumber]);

  return <canvas ref={canvasRef} className="block max-w-full bg-white shadow-sm" />;
}

export function PdfPreviewModal({
  isOpen,
  invoiceId,
  fullNumber,
  onClose,
}: PdfPreviewModalProps) {
  const toast = useToast();
  const [pdfDocument, setPdfDocument] = useState<PDFDocumentProxy | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    let cancelled = false;
    let loadingTask: PDFDocumentLoadingTask | null = null;

    if (isOpen) {
      setIsLoading(true);
      setPdfDocument(null);

      Promise.all([getInvoicePdfBytes(invoiceId), import('pdfjs-dist')])
        .then(async ([bytes, pdfjs]) => {
          pdfjs.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;
          loadingTask = pdfjs.getDocument({ data: new Uint8Array(bytes) });
          const loadedDocument = await loadingTask.promise;

          if (cancelled) {
            await loadingTask.destroy();
            return;
          }

          setPdfDocument(loadedDocument);
        })
        .catch((err: any) => {
          if (!cancelled) toast.error('Klaida', err?.message || 'Nepavyko sugeneruoti PDF');
        })
        .finally(() => {
          if (!cancelled) setIsLoading(false);
        });
    }

    return () => {
      cancelled = true;
      void loadingTask?.destroy();
    };
  }, [isOpen, invoiceId, reloadKey]);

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
            <Button variant="outline" size="sm" onClick={() => setReloadKey((key) => key + 1)} disabled={isLoading}>
              <RefreshCw className={`h-3.5 w-3.5 mr-1.5 ${isLoading ? 'animate-spin' : ''}`} />
              Atnaujinti
            </Button>
            <Button size="sm" onClick={handleSaveToDisk} disabled={isLoading || !pdfDocument}>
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
          ) : pdfDocument ? (
            <div className="h-full w-full overflow-auto p-4 flex flex-col items-center gap-4">
              {Array.from({ length: pdfDocument.numPages }, (_, index) => (
                <PdfPage key={index + 1} document={pdfDocument} pageNumber={index + 1} />
              ))}
            </div>
          ) : (
            <div className="text-xs text-destructive">Nepavyko atvaizduoti PDF</div>
          )}
        </div>
      </div>
    </Modal>
  );
}
