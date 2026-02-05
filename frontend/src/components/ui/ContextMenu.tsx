import React, { useEffect, useRef } from 'react';

export interface ContextMenuPosition {
  x: number;
  y: number;
  type: 'channel' | 'server' | 'user';
  id: number;
}

interface ContextMenuProps {
  position: ContextMenuPosition | null;
  onClose: () => void;
  onAction: (action: string, id: number, type: 'channel' | 'server' | 'user') => void;
}

export default function ContextMenu({ position, onClose, onAction }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        onClose();
      }
    };
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, [onClose]);

  if (!position) return null;

  const handleActionClick = (action: string) => {
    onAction(action, position.id, position.type);
    onClose();
  };

  return (
    <div 
      ref={menuRef}
      className="fixed bg-grabuge-black border border-grabuge-white shadow-hard z-50 flex flex-col min-w-[150px]"
      style={{ top: position.y, left: position.x }}
    >
      {/* --- MENU USER (Modération) --- */}
      {position.type === 'user' && (
        <>
           <button onClick={() => handleActionClick('promote')} className="text-left px-4 py-2 font-mono text-xs hover:bg-grabuge-acid hover:text-black transition-colors">PROMOTE_ADMIN</button>
           <button onClick={() => handleActionClick('demote')} className="text-left px-4 py-2 font-mono text-xs hover:bg-grabuge-acid hover:text-black transition-colors">DEMOTE_MEMBER</button>
           <div className="h-[1px] bg-gray-700 my-1"></div>
           <button onClick={() => handleActionClick('ban')} className="text-left px-4 py-2 font-mono text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white transition-colors">BAN_USER</button>
        </>
      )}

      {/* --- MENU SERVER --- */}
      {position.type === 'server' && (
        <>
            <button onClick={() => handleActionClick('rename')} className="text-left px-4 py-2 font-mono text-xs hover:bg-grabuge-acid hover:text-black transition-colors">RENAME</button>
            <button onClick={() => handleActionClick('leave')} className="text-left px-4 py-2 font-mono text-xs text-orange-500 hover:bg-orange-500 hover:text-white transition-colors">LEAVE</button>
            <button onClick={() => handleActionClick('delete')} className="text-left px-4 py-2 font-mono text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white transition-colors">DELETE</button>
        </>
      )}

      {/* --- MENU CHANNEL --- */}
      {position.type === 'channel' && (
        <>
            <button onClick={() => handleActionClick('rename')} className="text-left px-4 py-2 font-mono text-xs hover:bg-grabuge-acid hover:text-black transition-colors">RENAME</button>
            <button onClick={() => handleActionClick('delete')} className="text-left px-4 py-2 font-mono text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white transition-colors">DELETE</button>
        </>
      )}
    </div>
  );
}