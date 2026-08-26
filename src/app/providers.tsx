import React, { createContext, useContext, useState, useEffect, useCallback } from 'react';
import { SellerProfile, TaxProfile, DocumentSeries } from '@/bindings/api';
import { getSellers, getTaxProfiles, getSeries, getSetting, setSetting } from '@/lib/ipc';
import { ToastProvider } from '@/components/ui/toast';

interface SellerContextType {
  sellers: SellerProfile[];
  activeSeller: SellerProfile | null;
  taxProfiles: TaxProfile[];
  series: DocumentSeries[];
  setActiveSellerId: (id: string) => void;
  refreshSellers: () => Promise<void>;
  refreshTaxAndSeries: () => Promise<void>;
  isLoading: boolean;
}

const SellerContext = createContext<SellerContextType | null>(null);

export function AppProviders({ children }: { children: React.ReactNode }) {
  const [sellers, setSellers] = useState<SellerProfile[]>([]);
  const [activeSeller, setActiveSeller] = useState<SellerProfile | null>(null);
  const [taxProfiles, setTaxProfiles] = useState<TaxProfile[]>([]);
  const [series, setSeries] = useState<DocumentSeries[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  const refreshTaxAndSeries = useCallback(async () => {
    if (!activeSeller) {
      setTaxProfiles([]);
      setSeries([]);
      return;
    }
    try {
      const [taxes, serList] = await Promise.all([
        getTaxProfiles(activeSeller.id),
        getSeries(activeSeller.id),
      ]);
      setTaxProfiles(taxes);
      setSeries(serList);
    } catch (e) {
      console.error('Klaida kraunant mokesčių profilius ar serijas:', e);
    }
  }, [activeSeller]);

  const refreshSellers = useCallback(async () => {
    try {
      setIsLoading(true);
      const list = await getSellers();
      setSellers(list);

      const savedSellerId = await getSetting('active_seller_id');
      if (savedSellerId) {
        const found = list.find((s) => s.id === savedSellerId);
        if (found) {
          setActiveSeller(found);
          return;
        }
      }

      if (list.length > 0) {
        const active = list.find((s) => s.isActive) || list[0];
        setActiveSeller(active);
      } else {
        setActiveSeller(null);
      }
    } catch (err) {
      console.error('Klaida kraunant pardavėjus:', err);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    refreshSellers();
  }, [refreshSellers]);

  useEffect(() => {
    refreshTaxAndSeries();
  }, [activeSeller, refreshTaxAndSeries]);

  const setActiveSellerId = useCallback(
    (id: string) => {
      const found = sellers.find((s) => s.id === id);
      if (found) {
        setActiveSeller(found);
        setSetting('active_seller_id', id).catch(console.error);
      }
    },
    [sellers]
  );

  return (
    <ToastProvider>
      <SellerContext.Provider
        value={{
          sellers,
          activeSeller,
          taxProfiles,
          series,
          setActiveSellerId,
          refreshSellers,
          refreshTaxAndSeries,
          isLoading,
        }}
      >
        {children}
      </SellerContext.Provider>
    </ToastProvider>
  );
}

export function useSeller() {
  const ctx = useContext(SellerContext);
  if (!ctx) throw new Error('useSeller must be used within AppProviders');
  return ctx;
}
