import React, { useEffect, useRef } from 'react';

export interface ContextMenuPosition {
  x: number;
  y: number;
  type: 'channel' | 'server';
  id: number;
}

interface ContextMenuProps {
  position: ContextMenuPosition | null;
  onClose: () => void;
  onAction: (action: 'rename' | 'delete', id: number, type: 'channel' | 'server') => void;
}

export default function ContextMenu({ position, onClose, onAction }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);

  // Fermer le menu si on clique ailleurs
  useEffect(() => {
    const handleClick = () => onClose();
    window.addEventListener('click', handleClick);
    // Gestion du scroll pour fermer le menu
    window.addEventListener('scroll', handleClick);
    return () => {
      window.removeEventListener('click', handleClick);
      window.removeEventListener('scroll', handleClick);
    };
  }, [onClose]);

  if (!position) return null;

  return (
    <div 
      ref={menuRef}
      className="fixed z-50 bg-grabuge-black border-2 border-grabuge-white shadow-hard min-w-[160px] py-1 animate-in fade-in zoom-in-95 duration-100"
      style={{ top: position.y, left: position.x }}
      // Empêche le menu contextuel natif du navigateur sur notre menu custom
      onContextMenu={(e) => e.preventDefault()} 
    >
      <div className="px-3 py-2 border-b border-gray-800 text-[10px] font-mono text-gray-500 uppercase select-none">
        {position.type} :: {position.id}
      </div>
      
      <button 
        onClick={(e) => { e.stopPropagation(); onAction('rename', position.id, position.type); }}
        className="w-full text-left px-4 py-2 text-sm font-mono text-grabuge-white hover:bg-grabuge-acid hover:text-black transition-colors"
      >
        RENAME
      </button>
      
      <button 
        onClick={(e) => { e.stopPropagation(); onAction('delete', position.id, position.type); }}
        className="w-full text-left px-4 py-2 text-sm font-mono text-grabuge-danger hover:bg-grabuge-danger hover:text-white transition-colors"
      >
        DELETE
      </button>
    </div>
  );
}