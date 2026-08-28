import React, { useState, useEffect } from 'react';
import {
  LayoutDashboard,
  FileText,
  Users,
  BarChart3,
  Settings,
  Plus,
  Moon,
  Sun,
  Keyboard,
  ShieldCheck,
  Building2,
} from 'lucide-react';
import { Button } from '@/components/ui/button';
import { ShortcutsModal } from './ShortcutsModal';
import { useSeller } from '@/app/providers';
import { SellerModal } from '@/modules/sellers/SellerModal';

export type NavTab = 'dashboard' | 'invoices' | 'clients' | 'reports' | 'settings';

interface AppLayoutProps {
  currentTab: NavTab;
  onNavigate: (tab: NavTab) => void;
  onNewInvoice: () => void;
  children: React.ReactNode;
}

export function AppLayout({
  currentTab,
  onNavigate,
  onNewInvoice,
  children,
}: AppLayoutProps) {
  const { activeSeller, sellers, setActiveSellerId, refreshSellers } = useSeller();
  const [isShortcutsOpen, setIsShortcutsOpen] = useState(false);
  const [isSellerModalOpen, setIsSellerModalOpen] = useState(false);
  const [isDark, setIsDark] = useState(false);

  useEffect(() => {
    const isDarkMode = document.documentElement.classList.contains('dark');
    setIsDark(isDarkMode);
  }, []);

  const toggleTheme = () => {
    if (isDark) {
      document.documentElement.classList.remove('dark');
      setIsDark(false);
    } else {
      document.documentElement.classList.add('dark');
      setIsDark(true);
    }
  };

  // Klaviatūros trumpinių klausytojas
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const isCmdOrCtrl = e.metaKey || e.ctrlKey;
      if (isCmdOrCtrl && e.key.toLowerCase() === 'n') {
        if (!activeSeller) return;
        e.preventDefault();
        onNewInvoice();
      } else if (isCmdOrCtrl && e.key === '1') {
        e.preventDefault();
        onNavigate('dashboard');
      } else if (isCmdOrCtrl && e.key === '2') {
        e.preventDefault();
        onNavigate('invoices');
      } else if (isCmdOrCtrl && e.key === '3') {
        e.preventDefault();
        onNavigate('clients');
      } else if (isCmdOrCtrl && e.key === '4') {
        e.preventDefault();
        onNavigate('reports');
      } else if (isCmdOrCtrl && e.key === '5') {
        e.preventDefault();
        onNavigate('settings');
      } else if (e.key === '?' && !['INPUT', 'TEXTAREA'].includes((e.target as HTMLElement)?.tagName)) {
        e.preventDefault();
        setIsShortcutsOpen(true);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [activeSeller, onNavigate, onNewInvoice]);

  const navItems = [
    { id: 'dashboard' as NavTab, label: 'Suvestinė', icon: LayoutDashboard },
    { id: 'invoices' as NavTab, label: 'Sąskaitos', icon: FileText },
    { id: 'clients' as NavTab, label: 'Klientai', icon: Users },
    { id: 'reports' as NavTab, label: 'Ataskaitos', icon: BarChart3 },
    { id: 'settings' as NavTab, label: 'Nustatymai', icon: Settings },
  ];

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-background text-foreground select-none">
      {/* Kairioji šoninė juosta */}
      <aside className="w-56 shrink-0 border-r border-border bg-sidebar flex flex-col justify-between p-3">
        <div className="space-y-4">
          {/* Logo & antraštė */}
          <div className="flex items-center gap-2.5 px-2 py-1.5">
            <div className="h-7 w-7 rounded-md bg-primary flex items-center justify-center text-primary-foreground font-black text-sm shadow-xs">
              IV
            </div>
            <div>
              <div className="text-xs font-bold leading-tight">IV Sistema</div>
              <div className="text-[10px] text-muted-foreground flex items-center gap-1 font-medium">
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-500 inline-block" />
                Vietinė macOS programa
              </div>
            </div>
          </div>

          {/* Greitas naujos sąskaitos mygtukas */}
          <Button
            onClick={onNewInvoice}
            disabled={!activeSeller}
            className="w-full justify-start gap-2 shadow-xs font-semibold"
            size="sm"
          >
            <Plus className="h-4 w-4" />
            Nauja sąskaita
          </Button>

          {/* Navigacijos meniu */}
          <nav className="space-y-0.5">
            {navItems.map((item) => {
              const Icon = item.icon;
              const isActive = currentTab === item.id;
              return (
                <button
                  key={item.id}
                  onClick={() => onNavigate(item.id)}
                  className={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-md text-xs font-medium transition-colors cursor-pointer ${
                    isActive
                      ? 'bg-sidebar-accent text-sidebar-accent-foreground font-semibold shadow-2xs'
                      : 'text-sidebar-foreground/80 hover:bg-sidebar-accent/50 hover:text-sidebar-foreground'
                  }`}
                >
                  <Icon className={`h-4 w-4 ${isActive ? 'text-primary' : 'text-muted-foreground'}`} />
                  {item.label}
                </button>
              );
            })}
          </nav>
        </div>

        {/* Šoninės juostos apačia */}
        <div className="space-y-2 pt-3 border-t border-sidebar-border">
          <div className="flex items-center justify-between px-1">
            <button
              onClick={() => setIsShortcutsOpen(true)}
              className="text-[11px] text-muted-foreground hover:text-foreground flex items-center gap-1 cursor-pointer"
              title="Klaviatūros trumpiniai (?)"
            >
              <Keyboard className="h-3.5 w-3.5" />
              Trumpiniai
            </button>
            <button
              onClick={toggleTheme}
              className="text-muted-foreground hover:text-foreground p-1 rounded-md cursor-pointer"
              title="Keisti temą"
            >
              {isDark ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
            </button>
          </div>

          <div className="px-1 text-[10px] text-muted-foreground flex items-center justify-between">
            <span className="flex items-center gap-1">
              <ShieldCheck className="h-3 w-3 text-emerald-600" />
              Šifruotos kopijos
            </span>
            <span>v1.0.0</span>
          </div>
        </div>
      </aside>

      {/* Pagrindinis turinys */}
      <div className="flex flex-1 flex-col overflow-hidden">
        {/* Viršutinė antraštės juosta */}
        <header className="h-12 border-b border-border bg-background px-4 flex items-center justify-between shrink-0">
          <div className="flex items-center gap-2">
            {/* Aktyvus pardavėjas */}
            <div className="flex items-center gap-2">
              <Building2 className="h-4 w-4 text-muted-foreground" />
              {sellers.length > 0 ? (
                <select
                  value={activeSeller?.id || ''}
                  onChange={(e) => setActiveSellerId(e.target.value)}
                  className="h-7 rounded border border-input bg-background px-2 text-xs font-semibold focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                >
                  {sellers.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name} ({s.code})
                    </option>
                  ))}
                </select>
              ) : (
                <span className="text-xs text-muted-foreground italic">Nėra sukurto pardavėjo</span>
              )}
            </div>

            <Button
              variant="outline"
              size="sm"
              onClick={() => setIsSellerModalOpen(true)}
              className="h-7 text-xs"
            >
              {activeSeller ? 'Redaguoti pardavėją' : '+ Pridėti pardavėją'}
            </Button>
          </div>

          <div className="flex items-center gap-2">
            {activeSeller && (
              <span className="text-[11px] text-muted-foreground font-medium">
                IBAN: <span className="font-mono text-foreground">{activeSeller.iban}</span>
              </span>
            )}
          </div>
        </header>

        {/* Puslapio turinio sritis */}
        <main className="flex-1 overflow-auto p-4 bg-muted/15">
          {children}
        </main>
      </div>

      {/* Modalo langai */}
      <ShortcutsModal isOpen={isShortcutsOpen} onClose={() => setIsShortcutsOpen(false)} />
      {isSellerModalOpen && (
        <SellerModal
          isOpen={isSellerModalOpen}
          seller={activeSeller}
          onClose={() => {
            setIsSellerModalOpen(false);
            refreshSellers();
          }}
        />
      )}
    </div>
  );
}
