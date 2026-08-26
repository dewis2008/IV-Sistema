import React, { useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { SellerProfile } from '@/bindings/api';
import { saveSeller } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import { validateIbanLt, validateVatCodeLt } from '@/lib/validation';

interface SellerModalProps {
  isOpen: boolean;
  seller?: SellerProfile | null;
  onClose: () => void;
}

export function SellerModal({ isOpen, seller, onClose }: SellerModalProps) {
  const toast = useToast();
  const [isSaving, setIsSaving] = useState(false);

  const [name, setName] = useState('');
  const [code, setCode] = useState('');
  const [isVatPayer, setIsVatPayer] = useState(false);
  const [vatCode, setVatCode] = useState('');
  const [address, setAddress] = useState('');
  const [iban, setIban] = useState('');
  const [bankName, setBankName] = useState('');
  const [email, setEmail] = useState('');
  const [phone, setPhone] = useState('');

  useEffect(() => {
    if (seller) {
      setName(seller.name);
      setCode(seller.code);
      setIsVatPayer(seller.isVatPayer);
      setVatCode(seller.vatCode || '');
      setAddress(seller.address);
      setIban(seller.iban);
      setBankName(seller.bankName);
      setEmail(seller.email);
      setPhone(seller.phone);
    } else {
      setName('');
      setCode('');
      setIsVatPayer(false);
      setVatCode('');
      setAddress('');
      setIban('LT');
      setBankName('Swedbank');
      setEmail('');
      setPhone('');
    }
  }, [seller, isOpen]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!name.trim()) {
      toast.error('Klaida', 'Pardavėjo vardas / pavadinimas yra privalomas');
      return;
    }
    if (!code.trim()) {
      toast.error('Klaida', 'Pardavėjo asmens / įmonės kodas yra privalomas');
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

    if (isVatPayer && vatCode.trim()) {
      const vatCheck = validateVatCodeLt(vatCode);
      if (!vatCheck.isValid) {
        toast.error('Klaida', vatCheck.message || 'Neteisingas PVM kodas');
        return;
      }
    }

    try {
      setIsSaving(true);
      await saveSeller({
        id: seller?.id || null,
        name: name.trim(),
        code: code.trim(),
        isVatPayer,
        vatCode: isVatPayer ? vatCode.trim() : null,
        address: address.trim(),
        iban: iban.trim().replace(/\s+/g, ''),
        bankName: bankName.trim(),
        email: email.trim(),
        phone: phone.trim(),
        logoDataUrl: null,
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
              placeholder="Vardenis Pavardenis arba UAB Įmonė"
              required
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Asmens kodas / IV pažymos nr. / Įm. kodas *</label>
            <Input
              value={code}
              onChange={(e) => setCode(e.target.value)}
              placeholder="Pvz.: 123456 arba 39001010000"
              required
            />
          </div>

          <div className="space-y-1">
            <div className="flex items-center justify-between h-5">
              <label className="text-xs font-semibold">PVM mokėtojas</label>
              <input
                type="checkbox"
                checked={isVatPayer}
                onChange={(e) => setIsVatPayer(e.target.checked)}
                className="h-3.5 w-3.5 rounded border-input text-primary focus:ring-primary cursor-pointer"
              />
            </div>
            <Input
              value={vatCode}
              onChange={(e) => setVatCode(e.target.value)}
              placeholder="LT123456789"
              disabled={!isVatPayer}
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
