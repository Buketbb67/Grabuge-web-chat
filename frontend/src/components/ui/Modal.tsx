import React, { useEffect } from 'react';
import Button from './Button'; // Assure-toi d'avoir ton composant Button existant

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  title: string;
  children: React.ReactNode;
  onConfirm?: () => void;
  confirmLabel?: string;
}

export default function Modal({ 
  isOpen, 
  onClose, 
  title, 
  children, 
  onConfirm, 
  confirmLabel = "CONFIRM" 
}: ModalProps) {
  
  // Fermeture via la touche Échap
  useEffect(() => {
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', handleEsc);
    return () => window.removeEventListener('keydown', handleEsc);
  }, [onClose]);

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/80 backdrop-blur-sm animate-in fade-in duration-200">
      {/* Container "Brutalist" */}
      <div className="w-full max-w-md bg-grabuge-black border-3 border-grabuge-white shadow-hard relative zoom-in-95 duration-200">
        
        {/* Header */}
        <div className="bg-grabuge-white p-3 flex justify-between items-center select-none">
          <h3 className="font-display font-black italic text-grabuge-black text-xl uppercase tracking-tighter">
            {title}
          </h3>
          <button 
            onClick={onClose} 
            className="text-grabuge-black font-mono font-bold hover:text-grabuge-danger px-2"
          >
            [X]
          </button>
        </div>

        {/* Content */}
        <div className="p-6 text-grabuge-white">
          {children}
        </div>

        {/* Footer */}
        <div className="p-4 border-t-3 border-grabuge-white flex justify-end gap-4 bg-grabuge-surface">
          <button 
            onClick={onClose}
            className="font-mono text-xs text-gray-400 hover:text-white uppercase transition-colors"
          >
            Cancel
          </button>
          {onConfirm && (
            <Button onClick={onConfirm} variant="primary">
              {confirmLabel}
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}