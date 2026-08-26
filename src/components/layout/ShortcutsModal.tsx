import { Modal } from '@/components/ui/modal';

interface ShortcutsModalProps {
  isOpen: boolean;
  onClose: () => void;
}

export function ShortcutsModal({ isOpen, onClose }: ShortcutsModalProps) {
  const shortcuts = [
    { key: '⌘ / Ctrl + N', description: 'Nauja sąskaita faktūra (Draft)' },
    { key: '⌘ / Ctrl + 1', description: 'Atidaryti suvestinę (Dashboard)' },
    { key: '⌘ / Ctrl + 2', description: 'Atidaryti sąskaitų sąrašą' },
    { key: '⌘ / Ctrl + 3', description: 'Atidaryti klientų sąrašą' },
    { key: '⌘ / Ctrl + 4', description: 'Atidaryti ataskaitas' },
    { key: '⌘ / Ctrl + 5', description: 'Atidaryti nustatymus' },
    { key: 'Esc', description: 'Uždaryti bet kurį atidarytą langą / modalą' },
    { key: '?', description: 'Rodyti šią klaviatūros trumpinių lentelę' },
  ];

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Klaviatūros trumpiniai (Shortcuts)" maxWidth="md">
      <div className="divide-y text-xs">
        {shortcuts.map((s, idx) => (
          <div key={idx} className="flex items-center justify-between py-2">
            <span className="text-muted-foreground">{s.description}</span>
            <kbd className="rounded bg-muted px-2 py-1 font-mono text-[11px] font-semibold border border-border shadow-2xs">
              {s.key}
            </kbd>
          </div>
        ))}
      </div>
    </Modal>
  );
}
