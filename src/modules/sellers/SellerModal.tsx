import React, { useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { SellerProfile, TaxProfile } from '@/bindings/api';
import { saveSeller } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import { validateIbanLt } from '@/lib/validation';
import { parseMoneyCents } from '@/lib/money';

interface SellerModalProps {
  isOpen: boolean;
  seller?: SellerProfile | null;
  onClose: () => void;
}

export function SellerModal({ isOpen, seller, onClose }: SellerModalProps) {
  const toast = useToast();
  const [isSaving, setIsSaving] = useState(false);

  const isAccrualLocked = seller?.incomeRecognition === 'accrual';

  const [name, setName] = useState('');
  const [code, setCode] = useState('');
  const [address, setAddress] = useState('');
  const [iban, setIban] = useState('');
  const [bankName, setBankName] = useState('');
  const [email, setEmail] = useState('');
  const [phone, setPhone] = useState('');
  const [defaultHourlyRateStr, setDefaultHourlyRateStr] = useState('');
  const [isHealthInsured, setIsHealthInsured] = useState(true);
  const [incomeRecognition, setIncomeRecognition] = useState<'cash' | 'accrual'>('cash');
  const [taxProfile, setTaxProfile] = useState<TaxProfile>({
    minimumPsdMonths: 0,
    pensionAccumulation3Percent: false,
    vsdExempt: false,
  });

  useEffect(() => {
    if (seller) {
      setName(seller.name);
      setCode(seller.code);
      setAddress(seller.address);
      setIban(seller.iban);
      setBankName(seller.bankName);
      setEmail(seller.email);
      setPhone(seller.phone);
      setDefaultHourlyRateStr(seller.defaultHourlyRateCents ? (seller.defaultHourlyRateCents / 100).toFixed(2).replace('.', ',') : '');
      const insured = seller.isHealthInsured ?? true;
      setIsHealthInsured(insured);
      setIncomeRecognition(seller.incomeRecognition ?? 'cash');
      const defaultTaxProfile: TaxProfile = {
        minimumPsdMonths: insured ? 0 : 12,
        pensionAccumulation3Percent: false,
        vsdExempt: false,
      };
      setTaxProfile(seller.taxProfile ? {
        ...seller.taxProfile,
        minimumPsdMonths: seller.taxProfile.minimumPsdMonths ?? (insured ? 0 : 12),
      } : defaultTaxProfile);
    } else {
      setName('');
      setCode('');
      setAddress('');
      setIban('LT');
      setBankName('Swedbank');
      setEmail('');
      setPhone('');
      setDefaultHourlyRateStr('');
      setIsHealthInsured(true);
      setIncomeRecognition('cash');
      setTaxProfile({ minimumPsdMonths: 0, pensionAccumulation3Percent: false, vsdExempt: false });
    }
  }, [seller, isOpen]);

  const handleHealthInsuredChange = (checked: boolean) => {
    setIsHealthInsured(checked);
    setTaxProfile((prev) => ({
      ...prev,
      minimumPsdMonths: checked ? 0 : 12,
    }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!name.trim()) {
      toast.error('Klaida', 'Pardavėjo vardas / pavadinimas yra privalomas');
      return;
    }
    if (!code.trim()) {
      toast.error('Klaida', 'Pardavėjo asmens / IV pažymos kodas yra privalomas');
      return;
    }
    if (!address.trim()) {
      toast.error('Klaida', 'Pardavėjo adresas yra privalomas');
      return;
    }

    const ibanCheck = validateIbanLt(iban);
    if (!ibanCheck.isValid) {
      toast.error('Klaida', ibanCheck.message || 'Neteisingas IBAN formatas');
      return;
    }

    let parsedHourlyRateCents: number | null = null;
    if (defaultHourlyRateStr.trim()) {
      try {
        const cents = parseMoneyCents(defaultHourlyRateStr);
        if (cents < 0) {
          toast.error('Klaida', 'Valandinis įkainis negali būti neigiamas');
          return;
        }
        parsedHourlyRateCents = cents;
      } catch (_) {
        toast.error('Klaida', 'Neteisingas valandinio įkainio formatas');
        return;
      }
    }

    try {
      setIsSaving(true);

      await saveSeller({
        id: seller?.id || null,
        name: name.trim(),
        code: code.trim(),
        address: address.trim(),
        iban: iban.trim().replace(/\s+/g, ''),
        bankName: bankName.trim(),
        email: email.trim(),
        phone: phone.trim(),
        logoDataUrl: null,
        defaultHourlyRateCents: parsedHourlyRateCents,
        isHealthInsured,
        incomeRecognition: isAccrualLocked ? 'accrual' : incomeRecognition,
        taxProfile,
        isActive: true,
      });

      toast.success('Išsaugota', 'Pardavėjo profilis sėkmingai atnaujintas');
      onClose();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išsaugoti pardavėjo');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title={seller ? 'Redaguoti pardavėją' : 'Naujas pardavėjo profilis'}
      description="Pardavėjo rekvizitai, kurie bus naudojami išrašomose sąskaitose faktūrose"
      maxWidth="lg"
    >
      <form onSubmit={handleSubmit} className="space-y-3">
        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1 col-span-2">
            <label className="text-xs font-semibold">Pardavėjo vardas, pavardė / Pavadinimas *</label>
            <Input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Vardenis Pavardenis arba individuali veikla"
              required
            />
          </div>

          <div className="space-y-1 col-span-2">
            <label className="text-xs font-semibold">Asmens kodas / IV pažymos nr. *</label>
            <Input
              value={code}
              onChange={(e) => setCode(e.target.value)}
              placeholder="Pvz.: 123456 arba 39001010000"
              required
            />
          </div>

          <div className="space-y-1 col-span-2">
            <label className="text-xs font-semibold">Registracijos adresas *</label>
            <Input
              value={address}
              onChange={(e) => setAddress(e.target.value)}
              placeholder="Gatvė g. 1-2, Vilnius, Lietuva"
              required
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Banko sąskaita (IBAN) *</label>
            <Input
              value={iban}
              onChange={(e) => setIban(e.target.value.toUpperCase())}
              placeholder="LT00 0000 0000 0000 0000"
              required
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Banko pavadinimas *</label>
            <Input
              value={bankName}
              onChange={(e) => setBankName(e.target.value)}
              placeholder="Swedbank / SEB / Revolut"
              required
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">El. pašto adresas</label>
            <Input
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="info@pavyzdys.lt"
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Telefono numeris</label>
            <Input
              value={phone}
              onChange={(e) => setPhone(e.target.value)}
              placeholder="+370 600 00000"
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Valandinis įkainis (€/val.)</label>
            <Input
              value={defaultHourlyRateStr}
              onChange={(e) => setDefaultHourlyRateStr(e.target.value)}
              placeholder="Pvz.: 25,00"
            />
          </div>

          <div className="col-span-2 flex items-center gap-2 pt-2">
            <input
              type="checkbox"
              id="isHealthInsured"
              checked={isHealthInsured}
              onChange={(e) => handleHealthInsuredChange(e.target.checked)}
              className="h-4 w-4 rounded border-input bg-transparent text-primary shadow-sm focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
            />
            <label htmlFor="isHealthInsured" className="text-sm font-medium">
              Ar esate draustas sveikatos draudimu kitur (pvz. pagal darbo sutartį)?
              <span className="block text-xs text-muted-foreground font-normal">
                Jei ne, skaičiuojant mokesčius bus taikomas minimalus mėnesinis PSD mokestis.
              </span>
            </label>
          </div>

          <div className="space-y-2 col-span-2 rounded-md border border-border p-3">
            <p className="text-xs font-semibold">Individualios veiklos mokesčių nustatymai</p>
            <div className="flex flex-wrap items-center gap-4 text-sm">
              <label className="flex items-center gap-2">
                <span>Nedraustų mėnesių sk. (min. PSD):</span>
                <Input
                  type="number"
                  min="0"
                  max="12"
                  value={taxProfile.minimumPsdMonths}
                  onChange={(e) => setTaxProfile({
                    ...taxProfile,
                    minimumPsdMonths: Math.min(12, Math.max(0, Number(e.target.value) || 0)),
                  })}
                  className="h-8 w-16 text-center"
                />
              </label>
              <label className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={taxProfile.pensionAccumulation3Percent}
                  onChange={(e) => setTaxProfile({ ...taxProfile, pensionAccumulation3Percent: e.target.checked })}
                />
                Papildomai kaupiu pensijai (3 %)
              </label>
              <label className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={taxProfile.vsdExempt}
                  onChange={(e) => setTaxProfile({ ...taxProfile, vsdExempt: e.target.checked })}
                />
                VSD pirmųjų metų lengvata
              </label>
            </div>
          </div>

          <div className="space-y-1 col-span-2">
            <label htmlFor="incomeRecognition" className="text-xs font-semibold">Pajamų pripažinimo principas mokesčiams</label>
            <Select
              id="incomeRecognition"
              value={incomeRecognition}
              onChange={(e) => setIncomeRecognition(e.target.value as 'cash' | 'accrual')}
              disabled={isAccrualLocked}
            >
              <option value="cash" disabled={isAccrualLocked}>Pinigų principas — pagal realiai gautus mokėjimus</option>
              <option value="accrual">Kaupimo principas — pagal paslaugos suteikimo datą</option>
            </Select>
            {isAccrualLocked ? (
              <p className="text-[11px] text-amber-600 dark:text-amber-400 font-medium">
                Pagal VMI taisykles, pradėjus taikyti kaupimo apskaitos principą, grįžti prie pinigų principo negalima.
              </p>
            ) : (
              <p className="text-[10px] text-muted-foreground">
                Pasirinkimas naudojamas 2026 m. IV mokesčių bazei; prieš keisdami pasitarkite su buhalteriu.
              </p>
            )}
          </div>
        </div>

        <div className="flex justify-end gap-2 pt-3 border-t border-border">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            Atšaukti
          </Button>
          <Button type="submit" size="sm" disabled={isSaving}>
            {isSaving ? 'Saugoma...' : 'Išsaugoti pardavėją'}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
