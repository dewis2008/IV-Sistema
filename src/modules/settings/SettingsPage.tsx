import { useState, useEffect } from 'react';
import { useSeller } from '@/app/providers';
import { Card, CardHeader, CardTitle, CardContent, CardDescription } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import { useToast } from '@/components/ui/toast';
import {
  saveTaxProfile,
  saveSeries,
  createBackup,
  restoreBackup,
  getAppStorageInfo,
} from '@/lib/ipc';
import {
  Shield,
  FileText,
  Percent,
  Database,
  Building,
  Lock,
  Download,
  Upload,
  Plus,
  FolderOpen,
} from 'lucide-react';
import { save, open } from '@tauri-apps/plugin-dialog';
import { SellerModal } from '@/modules/sellers/SellerModal';

export function SettingsPage() {
  const toast = useToast();
  const { activeSeller, taxProfiles, series, refreshTaxAndSeries, refreshSellers } = useSeller();

  const [activeTab, setActiveTab] = useState('backup');
  const [isSellerModalOpen, setIsSellerModalOpen] = useState(false);
  const [storageInfo, setStorageInfo] = useState<{ dbPath: string; pdfDir: string } | null>(null);

  // Backup būsenos
  const [backupPassword, setBackupPassword] = useState('');
  const [isCreatingBackup, setIsCreatingBackup] = useState(false);

  // Restore būsenos
  const [restorePassword, setRestorePassword] = useState('');
  const [isRestoring, setIsRestoring] = useState(false);

  // Nauja serija
  const [newSeriesCode, setNewSeriesCode] = useState('');
  const [newSeriesType, setNewSeriesType] = useState<'invoice' | 'credit_note'>('invoice');
  const [newSeriesStartNum, setNewSeriesStartNum] = useState('1');
  const [newSeriesDigits, setNewSeriesDigits] = useState('4');

  // Naujas mokesčių profilis
  const [newTaxName, setNewTaxName] = useState('');
  const [newTaxRatePercent, setNewTaxRatePercent] = useState('21');
  const [newTaxLegalRef, setNewTaxLegalRef] = useState('');

  useEffect(() => {
    getAppStorageInfo().then(setStorageInfo).catch(console.error);
  }, []);

  const handleCreateBackup = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!backupPassword || backupPassword.length < 6) {
      toast.error('Klaida', 'Slaptažodis turi būti bent 6 simbolių ilgio');
      return;
    }

    try {
      setIsCreatingBackup(true);
      const defaultFilename = `iv_backup_${new Date().toISOString().replace(/[:.]/g, '-')}.ivbackup`;
      const targetPath = await save({
        filters: [{ name: 'IV Atsarginė kopija (.ivbackup)', extensions: ['ivbackup'] }],
        defaultPath: defaultFilename,
      });

      if (targetPath) {
        const res = await createBackup(targetPath, backupPassword);
        toast.success(
          'Atsarginė kopija sukurta!',
          `Failas užšifruotas su Argon2id + AES-256-GCM (${(res.fileSizeBytes / 1024).toFixed(1)} KB)`
        );
        setBackupPassword('');
      }
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sukurti atsarginės kopijos');
    } finally {
      setIsCreatingBackup(false);
    }
  };

  const handleRestoreBackup = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!restorePassword) {
      toast.error('Klaida', 'Įveskite atsarginės kopijos slaptažodį');
      return;
    }

    if (
      !window.confirm(
        'DĖMESIO: Atstačius atsarginę kopiją, dabartiniai duomenys bus pakeisti archyvo duomenimis. Prieš atstatymą bus automatiškai sukurta dabartinės būsenos saugumo kopija. Tęsti?'
      )
    ) {
      return;
    }

    try {
      setIsRestoring(true);
      const selectedPath = await open({
        multiple: false,
        directory: false,
        filters: [{ name: 'IV Atsarginė kopija (.ivbackup)', extensions: ['ivbackup'] }],
      });

      if (selectedPath && typeof selectedPath === 'string') {
        const res = await restoreBackup(selectedPath, restorePassword);
        toast.success(
          'Duomenys sėkmingai atstatyti!',
          `Atkurta: ${res.restoredInvoices} sąsk., ${res.restoredClients} klientai`
        );
        setRestorePassword('');
        await refreshSellers();
        await refreshTaxAndSeries();
      }
    } catch (err: any) {
      toast.error('Atstatymo klaida', err?.message || 'Nepavyko atkurti duomenų iš archyvo');
    } finally {
      setIsRestoring(false);
    }
  };

  const handleAddSeries = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeSeller) return;
    if (!newSeriesCode.trim()) {
      toast.error('Klaida', 'Nurodykite serijos kodą');
      return;
    }

    try {
      await saveSeries({
        id: null,
        sellerProfileId: activeSeller.id,
        docType: newSeriesType,
        series: newSeriesCode.trim().toUpperCase(),
        nextNumber: parseInt(newSeriesStartNum, 10) || 1,
        digitCount: parseInt(newSeriesDigits, 10) || 4,
        isActive: true,
      });

      toast.success('Išsaugota', `Serija ${newSeriesCode.toUpperCase()} sėkmingai sukurta`);
      setNewSeriesCode('');
      refreshTaxAndSeries();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sukurti serijos');
    }
  };

  const handleAddTaxProfile = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeSeller) return;
    if (!newTaxName.trim()) {
      toast.error('Klaida', 'Nurodykite mokesčio pavadinimą');
      return;
    }

    const rateBp = Math.round(parseFloat(newTaxRatePercent) * 100);

    try {
      await saveTaxProfile({
        id: null,
        sellerProfileId: activeSeller.id,
        name: newTaxName.trim(),
        rateBasisPoints: rateBp,
        schemeCode: rateBp === 2100 ? 'STANDARD_21' : rateBp === 0 ? 'ZERO_0' : `CUSTOM_${rateBp}`,
        legalReference: newTaxLegalRef.trim() || null,
        isDefault: false,
        isActive: true,
      });

      toast.success('Išsaugota', 'Mokesčių profilis sėkmingai sukurtas');
      setNewTaxName('');
      setNewTaxLegalRef('');
      refreshTaxAndSeries();
    } catch (err: any) {
      toast.error('Klaida', err?.message || 'Nepavyko sukurti mokesčių profilio');
    }
  };

  return (
    <div className="space-y-4 max-w-4xl">
      <div>
        <h1 className="text-lg font-bold tracking-tight">Programos Nustatymai</h1>
        <p className="text-xs text-muted-foreground">
          Pardavėjo rekvizitai, serijos, mokesčių tarifai ir šifruotos atsarginės kopijos
        </p>
      </div>

      <Tabs value={activeTab} onValueChange={setActiveTab}>
        <TabsList className="bg-card border p-1 rounded-lg">
          <TabsTrigger value="backup" className="gap-1.5">
            <Shield className="h-3.5 w-3.5" />
            Atsarginės kopijos & Saugykla
          </TabsTrigger>
          <TabsTrigger value="series" className="gap-1.5">
            <FileText className="h-3.5 w-3.5" />
            Dokumentų serijos
          </TabsTrigger>
          <TabsTrigger value="taxes" className="gap-1.5">
            <Percent className="h-3.5 w-3.5" />
            Mokesčių profiliai (PVM)
          </TabsTrigger>
          <TabsTrigger value="seller" className="gap-1.5">
            <Building className="h-3.5 w-3.5" />
            Pardavėjo profilis
          </TabsTrigger>
        </TabsList>

        {/* 1. Atsarginės kopijos & Saugykla */}
        <TabsContent value="backup" className="space-y-4 pt-2">
          <div className="grid grid-cols-2 gap-4">
            {/* Kurti backup */}
            <Card>
              <CardHeader className="p-4 pb-2 border-b">
                <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
                  <Lock className="h-4 w-4 text-primary" />
                  Sukurti šifruotą atsarginę kopiją
                </CardTitle>
                <CardDescription className="text-xs">
                  Eksportuoja SQLite duomenų bazę ir visus PDF į vieną `.ivbackup` konteinerį
                </CardDescription>
              </CardHeader>
              <CardContent className="p-4">
                <form onSubmit={handleCreateBackup} className="space-y-3">
                  <div className="space-y-1">
                    <label className="text-xs font-semibold">Šifravimo slaptažodis *</label>
                    <Input
                      type="password"
                      value={backupPassword}
                      onChange={(e) => setBackupPassword(e.target.value)}
                      placeholder="Įveskite saugų slaptažodį..."
                      required
                    />
                    <p className="text-[10px] text-muted-foreground">
                      Slaptažodis naudojamas Argon2id raktų išvedimui + AES-256-GCM. Pamiršus
                      slaptažodį, kopijos atkurti bus neįmanoma.
                    </p>
                  </div>

                  <Button type="submit" size="sm" className="w-full" disabled={isCreatingBackup}>
                    <Download className="h-3.5 w-3.5 mr-1.5" />
                    {isCreatingBackup ? 'Kuriama ir šifruojama...' : 'Eksportuoti .ivbackup'}
                  </Button>
                </form>
              </CardContent>
            </Card>

            {/* Atkurti iš backup */}
            <Card>
              <CardHeader className="p-4 pb-2 border-b">
                <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
                  <Database className="h-4 w-4 text-amber-500" />
                  Atkurti duomenis iš atsarginės kopijos
                </CardTitle>
                <CardDescription className="text-xs">
                  Atstato visą duomenų bazę ir PDF failus iš šifruoto `.ivbackup` failo
                </CardDescription>
              </CardHeader>
              <CardContent className="p-4">
                <form onSubmit={handleRestoreBackup} className="space-y-3">
                  <div className="space-y-1">
                    <label className="text-xs font-semibold">Atsarginės kopijos slaptažodis *</label>
                    <Input
                      type="password"
                      value={restorePassword}
                      onChange={(e) => setRestorePassword(e.target.value)}
                      placeholder="Įveskite archyvo slaptažodį..."
                      required
                    />
                    <p className="text-[10px] text-muted-foreground">
                      Prieš atstatant, sistema automatiškai sukurs pre-restore saugumo kopiją.
                    </p>
                  </div>

                  <Button
                    type="submit"
                    variant="destructive"
                    size="sm"
                    className="w-full"
                    disabled={isRestoring}
                  >
                    <Upload className="h-3.5 w-3.5 mr-1.5" />
                    {isRestoring ? 'Tikrinama ir atkuriama...' : 'Pasirinkti .ivbackup ir atkurti'}
                  </Button>
                </form>
              </CardContent>
            </Card>
          </div>

          {/* Saugyklos informacija */}
          <Card>
            <CardHeader className="p-4 pb-2 border-b">
              <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-2">
                <FolderOpen className="h-4 w-4 text-primary" />
                Duomenų saugyklos vieta kompiuteryje
              </CardTitle>
            </CardHeader>
            <CardContent className="p-4 text-xs space-y-2">
              <div className="flex flex-col space-y-0.5">
                <span className="text-muted-foreground font-medium">SQLite duomenų bazė:</span>
                <code className="p-1.5 rounded bg-muted font-mono text-[11px] select-all border">
                  {storageInfo?.dbPath || '-'}
                </code>
              </div>
              <div className="flex flex-col space-y-0.5">
                <span className="text-muted-foreground font-medium">Sugeneruoti PDF failai:</span>
                <code className="p-1.5 rounded bg-muted font-mono text-[11px] select-all border">
                  {storageInfo?.pdfDir || '-'}
                </code>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* 2. Dokumentų serijos */}
        <TabsContent value="series" className="space-y-4 pt-2">
          <Card>
            <CardHeader className="p-4 pb-2 border-b">
              <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground">
                Dokumentų serijų valdymas
              </CardTitle>
              <CardDescription className="text-xs">
                Kiekviena serija užtikrina griežtai didėjantį ir nepernaudojamą dokumentų numerį
              </CardDescription>
            </CardHeader>
            <CardContent className="p-4 space-y-4">
              <div className="border rounded-md overflow-hidden bg-card">
                <table className="w-full text-xs">
                  <thead className="bg-muted/40 border-b">
                    <tr>
                      <th className="p-2.5 text-left">Dokumento tipas</th>
                      <th className="p-2.5 text-left">Serija</th>
                      <th className="p-2.5 text-center">Kitas numeris</th>
                      <th className="p-2.5 text-center">Formatas</th>
                      <th className="p-2.5 text-center">Būsena</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y font-mono">
                    {series.map((s) => (
                      <tr key={s.id} className="hover:bg-muted/20">
                        <td className="p-2.5 font-sans font-medium">
                          {s.docType === 'credit_note' ? 'Kreditinė sąskaita' : 'Sąskaita faktūra'}
                        </td>
                        <td className="p-2.5 font-bold text-primary">{s.series}</td>
                        <td className="p-2.5 text-center">#{s.nextNumber}</td>
                        <td className="p-2.5 text-center text-muted-foreground">
                          {s.series}-{String(s.nextNumber).padStart(s.digitCount, '0')}
                        </td>
                        <td className="p-2.5 text-center font-sans">
                          {s.isActive ? (
                            <Badge variant="success">Aktyvi</Badge>
                          ) : (
                            <Badge variant="muted">Neaktyvi</Badge>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              {/* Naujos serijos pridėjimas */}
              <form onSubmit={handleAddSeries} className="p-3 rounded-lg border bg-muted/20 space-y-3">
                <div className="font-bold text-xs">Pridėti naują seriją</div>
                <div className="grid grid-cols-4 gap-3">
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Tipas</label>
                    <Select
                      value={newSeriesType}
                      onChange={(e) => setNewSeriesType(e.target.value as any)}
                      className="h-8"
                    >
                      <option value="invoice">Sąskaita faktūra</option>
                      <option value="credit_note">Kreditinė sąskaita</option>
                    </Select>
                  </div>
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Serijos kodas (pvz. SF, IV, KS)</label>
                    <Input
                      value={newSeriesCode}
                      onChange={(e) => setNewSeriesCode(e.target.value.toUpperCase())}
                      placeholder="SF"
                      className="h-8 font-mono"
                      required
                    />
                  </div>
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Pradinis numeris</label>
                    <Input
                      type="number"
                      value={newSeriesStartNum}
                      onChange={(e) => setNewSeriesStartNum(e.target.value)}
                      className="h-8 font-mono"
                      min="1"
                    />
                  </div>
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Skaitmenų kiekis (pvz. 4 &rarr; 0001)</label>
                    <Input
                      type="number"
                      value={newSeriesDigits}
                      onChange={(e) => setNewSeriesDigits(e.target.value)}
                      className="h-8 font-mono"
                      min="1"
                      max="8"
                    />
                  </div>
                </div>

                <Button type="submit" size="sm">
                  <Plus className="h-3.5 w-3.5 mr-1" />
                  Sukurti seriją
                </Button>
              </form>
            </CardContent>
          </Card>
        </TabsContent>

        {/* 3. Mokesčių profiliai */}
        <TabsContent value="taxes" className="space-y-4 pt-2">
          <Card>
            <CardHeader className="p-4 pb-2 border-b">
              <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground">
                Mokesčių profiliai (PVM tarifai)
              </CardTitle>
              <CardDescription className="text-xs">
                Versijuojami mokesčių tarifai ir teisinės pastabos PDF dokumentams
              </CardDescription>
            </CardHeader>
            <CardContent className="p-4 space-y-4">
              <div className="border rounded-md overflow-hidden bg-card">
                <table className="w-full text-xs">
                  <thead className="bg-muted/40 border-b">
                    <tr>
                      <th className="p-2.5 text-left">Pavadinimas</th>
                      <th className="p-2.5 text-center">Tarifas</th>
                      <th className="p-2.5 text-left">Teisinė nuoroda / Pastaba</th>
                      <th className="p-2.5 text-center">Versija</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y">
                    {taxProfiles.map((tp) => (
                      <tr key={tp.id} className="hover:bg-muted/20">
                        <td className="p-2.5 font-semibold text-foreground">{tp.name}</td>
                        <td className="p-2.5 text-center font-mono">
                          <Badge variant="outline">{tp.rateBasisPoints / 100}%</Badge>
                        </td>
                        <td className="p-2.5 text-muted-foreground">{tp.legalReference || '-'}</td>
                        <td className="p-2.5 text-center font-mono text-[11px]">v{tp.version}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              {/* Naujo mokesčio profilio pridėjimas */}
              <form onSubmit={handleAddTaxProfile} className="p-3 rounded-lg border bg-muted/20 space-y-3">
                <div className="font-bold text-xs">Pridėti naują PVM tarifą</div>
                <div className="grid grid-cols-3 gap-3">
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Mokesčio pavadinimas *</label>
                    <Input
                      value={newTaxName}
                      onChange={(e) => setNewTaxName(e.target.value)}
                      placeholder="Pvz.: Lengvatinis PVM 9%"
                      className="h-8"
                      required
                    />
                  </div>
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Tarifas procentais (%) *</label>
                    <Input
                      type="number"
                      value={newTaxRatePercent}
                      onChange={(e) => setNewTaxRatePercent(e.target.value)}
                      placeholder="21"
                      className="h-8 font-mono"
                      step="0.1"
                      required
                    />
                  </div>
                  <div className="space-y-1">
                    <label className="text-[11px] font-semibold">Teisinė pastaba (neprivaloma)</label>
                    <Input
                      value={newTaxLegalRef}
                      onChange={(e) => setNewTaxLegalRef(e.target.value)}
                      placeholder="Pagal PVMĮ 19 str..."
                      className="h-8"
                    />
                  </div>
                </div>

                <Button type="submit" size="sm">
                  <Plus className="h-3.5 w-3.5 mr-1" />
                  Pridėti mokesčio profilį
                </Button>
              </form>
            </CardContent>
          </Card>
        </TabsContent>

        {/* 4. Pardavėjo profilis */}
        <TabsContent value="seller" className="space-y-4 pt-2">
          {activeSeller ? (
            <Card>
              <CardHeader className="p-4 pb-2 border-b flex flex-row items-center justify-between">
                <div>
                  <CardTitle className="text-xs font-bold uppercase tracking-wider text-muted-foreground">
                    Aktyvus pardavėjas: {activeSeller.name}
                  </CardTitle>
                  <CardDescription className="text-xs">
                    Kodas: {activeSeller.code} | {activeSeller.isVatPayer ? `PVM: ${activeSeller.vatCode}` : 'Ne PVM mokėtojas'}
                  </CardDescription>
                </div>
                <Button size="sm" onClick={() => setIsSellerModalOpen(true)}>
                  Redaguoti duomenis
                </Button>
              </CardHeader>
              <CardContent className="p-4 grid grid-cols-2 gap-3 text-xs">
                <div>
                  <span className="text-muted-foreground">Adresas:</span>{' '}
                  <span className="font-medium">{activeSeller.address}</span>
                </div>
                <div>
                  <span className="text-muted-foreground">IBAN sąskaita:</span>{' '}
                  <span className="font-mono font-semibold">{activeSeller.iban}</span>
                </div>
                <div>
                  <span className="text-muted-foreground">Bankas:</span>{' '}
                  <span className="font-medium">{activeSeller.bankName}</span>
                </div>
                <div>
                  <span className="text-muted-foreground">El. paštas:</span>{' '}
                  <span className="font-medium">{activeSeller.email || '-'}</span>
                </div>
                <div>
                  <span className="text-muted-foreground">Telefonas:</span>{' '}
                  <span className="font-medium">{activeSeller.phone || '-'}</span>
                </div>
              </CardContent>
            </Card>
          ) : (
            <Card className="p-6 text-center">
              <Button onClick={() => setIsSellerModalOpen(true)}>
                + Sukurti pirmąjį pardavėjo profilį
              </Button>
            </Card>
          )}
        </TabsContent>
      </Tabs>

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
