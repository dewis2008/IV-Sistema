import React, { useState, useEffect } from 'react';
import { Modal } from '@/components/ui/modal';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { Client } from '@/bindings/api';
import { saveClient } from '@/lib/ipc';
import { useToast } from '@/components/ui/toast';
import { validateVatCodeLt } from '@/lib/validation';

interface ClientModalProps {
  isOpen: boolean;
  client?: Client | null;
  onClose: () => void;
  onSaved: () => void;
}

export function ClientModal({ isOpen, client, onClose, onSaved }: ClientModalProps) {
  const toast = useToast();
  const [isSaving, setIsSaving] = useState(false);

  const [clientType, setClientType] = useState<'individual' | 'company'>('company');
  const [name, setName] = useState('');
  const [code, setCode] = useState('');
  const [vatCode, setVatCode] = useState('');
  const [address, setAddress] = useState('');
  const [email, setEmail] = useState('');
  const [phone, setPhone] = useState('');
  const [notes, setNotes] = useState('');

  useEffect(() => {
    if (client) {
      setClientType(client.clientType);
      setName(client.name);
      setCode(client.code || '');
      setVatCode(client.vatCode || '');
      setAddress(client.address);
      setEmail(client.email || '');
      setPhone(client.phone || '');
      setNotes(client.notes || '');
    } else {
      setClientType('company');
      setName('');
      setCode('');
      setVatCode('');
      setAddress('');
      setEmail('');
      setPhone('');
      setNotes('');
    }
  }, [client, isOpen]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!name.trim()) {
      toast.error('Klaida', 'Kliento pavadinimas / vardas yra privalomas');
      return;
    }
    if (!address.trim()) {
      toast.error('Klaida', 'Kliento adresas yra privalomas');
      return;
    }

    if (vatCode.trim()) {
      const vatCheck = validateVatCodeLt(vatCode);
      if (!vatCheck.isValid) {
        toast.error('Klaida', vatCheck.message || 'Neteisingas PVM kodo formatas');
        return;
      }
    }

    try {
      setIsSaving(true);
      await saveClient({
        id: client?.id || null,
        clientType,
        name: name.trim(),
        code: code.trim() ? code.trim() : null,
        vatCode: vatCode.trim() ? vatCode.trim() : null,
        address: address.trim(),
        email: email.trim() ? email.trim() : null,
        phone: phone.trim() ? phone.trim() : null,
        notes: notes.trim() ? notes.trim() : null,
        isArchived: client?.isArchived || false,
      });

      toast.success('Išsaugota', 'Klientas sėkmingai išsaugotas');
      onSaved();
      onClose();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko išsaugoti kliento');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title={client ? 'Redaguoti klientą' : 'Naujas klientas'}
      description="Kliento duomenys sąskaitų faktūrų išrašymui"
      maxWidth="md"
    >
      <form onSubmit={handleSubmit} className="space-y-3">
        <div className="flex gap-4 p-1 bg-muted/40 rounded-md">
          <label className="flex items-center gap-2 text-xs font-medium cursor-pointer">
            <input
              type="radio"
              name="clientType"
              checked={clientType === 'company'}
              onChange={() => setClientType('company')}
              className="text-primary focus:ring-primary"
            />
            Juridinis asmuo (Įmonė)
          </label>
          <label className="flex items-center gap-2 text-xs font-medium cursor-pointer">
            <input
              type="radio"
              name="clientType"
              checked={clientType === 'individual'}
              onChange={() => setClientType('individual')}
              className="text-primary focus:ring-primary"
            />
            Fizinis asmuo
          </label>
        </div>

        <div className="space-y-1">
          <label className="text-xs font-semibold">
            {clientType === 'company' ? 'Įmonės pavadinimas *' : 'Vardas, Pavardė *'}
          </label>
          <Input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder={clientType === 'company' ? 'UAB „Pavyzdys“' : 'Jonas Jonaitis'}
            required
          />
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs font-semibold">
              {clientType === 'company' ? 'Įmonės kodas' : 'Asmens / IV kodas'}
            </label>
            <Input
              value={code}
              onChange={(e) => setCode(e.target.value)}
              placeholder={clientType === 'company' ? '300123456' : '38501010000'}
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">PVM mokėtojo kodas</label>
            <Input
              value={vatCode}
              onChange={(e) => setVatCode(e.target.value)}
              placeholder="LT100001234512"
            />
          </div>
        </div>

        <div className="space-y-1">
          <label className="text-xs font-semibold">Adresas *</label>
          <Input
            value={address}
            onChange={(e) => setAddress(e.target.value)}
            placeholder="Vilniaus g. 10-5, Vilnius"
            required
          />
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs font-semibold">El. paštas</label>
            <Input
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="buhalterija@imone.lt"
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-semibold">Telefonas</label>
            <Input
              value={phone}
              onChange={(e) => setPhone(e.target.value)}
              placeholder="+370 600 00000"
            />
          </div>
        </div>

        <div className="space-y-1">
          <label className="text-xs font-semibold">Pastabos / Vidinė informacija</label>
          <Textarea
            value={notes}
            onChange={(e) => setNotes(e.target.value)}
            placeholder="Papildoma informacija apie klientą..."
            rows={2}
          />
        </div>

        <div className="flex justify-end gap-2 pt-3 border-t border-border">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            Atšaukti
          </Button>
          <Button type="submit" size="sm" disabled={isSaving}>
            {isSaving ? 'Saugoma...' : 'Išsaugoti'}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
