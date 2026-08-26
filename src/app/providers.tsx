import React, { createContext, useContext, useState, useEffect, useCallback } from 'react';
import { SellerProfile, DocumentSeries } from '@/bindings/api';
import { getSellers, getSeries, getSetting, setSetting } from '@/lib/ipc';
import { ToastProvider } from '@/components/ui/toast';

interface SellerContextType {
  sellers: SellerProfile[];
  activeSeller: SellerProfile | null;
  series: DocumentSeries[];
  setActiveSellerId: (id: string) => void;
  refreshSellers: () => Promise<void>;
  refreshTaxAndSeries: () => Promise<void>;
  refreshSeries: () => Promise<void>;
  isLoading: boolean;
}

const SellerContext = createContext<SellerContextType | null>(null);

export function AppProviders({ children }: { children: React.ReactNode }) {
  const [sellers, setSellers] = useState<SellerProfile[]>([]);
  const [activeSeller, setActiveSeller] = useState<SellerProfile | null>(null);
  const [series, setSeries] = useState<DocumentSeries[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  const refreshSeries = useCallback(async () => {
    if (!activeSeller) {
      setSeries([]);
      return;
    }
    try {
      const serList = await getSeries(activeSeller.id);
      setSeries(serList);
    } catch (e) {
      console.error('Klaida kraunant serijas:', e);
    }
  }, [activeSeller]);

  const refreshTaxAndSeries = refreshSeries;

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
    refreshSeries();
  }, [activeSeller, refreshSeries]);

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
          series,
          setActiveSellerId,
          refreshSellers,
          refreshTaxAndSeries,
          refreshSeries,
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
