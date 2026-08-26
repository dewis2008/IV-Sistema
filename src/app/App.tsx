import { useState } from 'react';
import { AppProviders } from './providers';
import { AppLayout, NavTab } from '@/components/layout/AppLayout';
import { DashboardPage } from '@/modules/dashboard/DashboardPage';
import { InvoicesPage } from '@/modules/invoices/InvoicesPage';
import { ClientsPage } from '@/modules/clients/ClientsPage';
import { ReportsPage } from '@/modules/reports/ReportsPage';
import { SettingsPage } from '@/modules/settings/SettingsPage';
import { InvoiceEditorModal } from '@/modules/invoices/InvoiceEditorModal';

function AppContent() {
  const [currentTab, setCurrentTab] = useState<NavTab>('dashboard');
  const [isNewInvoiceOpen, setIsNewInvoiceOpen] = useState(false);

  return (
    <AppLayout
      currentTab={currentTab}
      onNavigate={setCurrentTab}
      onNewInvoice={() => setIsNewInvoiceOpen(true)}
    >
      {currentTab === 'dashboard' && (
        <DashboardPage
          onNewInvoice={() => setIsNewInvoiceOpen(true)}
          onNavigate={setCurrentTab}
        />
      )}
      {currentTab === 'invoices' && <InvoicesPage />}
      {currentTab === 'clients' && <ClientsPage />}
      {currentTab === 'reports' && <ReportsPage />}
      {currentTab === 'settings' && <SettingsPage />}

      {isNewInvoiceOpen && (
        <InvoiceEditorModal
          isOpen={isNewInvoiceOpen}
          invoiceDetail={null}
          onClose={() => setIsNewInvoiceOpen(false)}
          onSaved={() => {
            setIsNewInvoiceOpen(false);
            setCurrentTab('invoices');
          }}
        />
      )}
    </AppLayout>
  );
}

export function App() {
  return (
    <AppProviders>
      <AppContent />
    </AppProviders>
  );
}

export default App;
