import React, { useEffect, useRef } from 'react';

export interface ContextMenuPosition {
  x: number;
  y: number;
  type: 'channel' | 'server' | 'user';
  id: number;
  userRole?: string;   // Ton rôle
  targetRole?: string; // Le rôle de la personne cliquée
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

  const myRole = (position.userRole || 'member').toLowerCase();
  const targetRole = (position.targetRole || 'member').toLowerCase();
  
  const isOwner = myRole === 'owner';
  const isAdmin = myRole === 'admin';

  return (
    <div 
      ref={menuRef}
      className="fixed bg-black border-2 border-grabuge-white shadow-[4px_4px_0px_0px_rgba(255,255,255,1)] z-50 flex flex-col min-w-[180px] font-mono py-1"
      style={{ top: position.y, left: position.x }}
    >
      {/* SECTION SERVEUR */}
      {position.type === 'server' && (
        <>
            {(isAdmin || isOwner) && (
                <button onClick={() => handleActionClick('invite')} className="text-left px-4 py-2 text-xs text-grabuge-acid hover:bg-grabuge-acid hover:text-black font-bold uppercase tracking-tighter">
                    {'>'} copy_access_id
                </button>
            )}
            {(isAdmin || isOwner) && (
                <button onClick={() => handleActionClick('rename')} className="text-left px-4 py-2 text-xs text-white hover:bg-white hover:text-black font-bold uppercase tracking-tighter">
                    {'>'} rename_node
                </button>
            )}
            <div className="h-[2px] bg-white/20 my-1"></div>
            {!isOwner && (
                <button onClick={() => handleActionClick('leave')} className="text-left px-4 py-2 text-xs text-orange-500 hover:bg-orange-500 hover:text-white font-bold uppercase tracking-tighter">
                    {'>'} disconnect_from_node
                </button>
            )}
            {isOwner && (
                <button onClick={() => handleActionClick('delete')} className="text-left px-4 py-2 text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white font-bold uppercase tracking-tighter">
                    {'>'} destroy_node_permanently
                </button>
            )}
        </>
      )}

      {/* SECTION CHANNEL */}
      {position.type === 'channel' && (isAdmin || isOwner) && (
        <>
            <button onClick={() => handleActionClick('rename')} className="text-left px-4 py-2 text-xs text-white hover:bg-white hover:text-black font-bold uppercase tracking-tighter">
                {'>'} rename_stream
            </button>
            <button onClick={() => handleActionClick('delete')} className="text-left px-4 py-2 text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white font-bold uppercase tracking-tighter">
                {'>'} terminate_stream
            </button>
        </>
      )}

      {/* SECTION USER (MODÉRATION FINALE) */}
      {position.type === 'user' && (
        <>
            {/* Si je suis Owner */}
            {isOwner && (
              <>
                {targetRole === 'member' && (
                  <button onClick={() => handleActionClick('promote')} className="text-left px-4 py-2 text-xs text-grabuge-acid hover:bg-grabuge-acid hover:text-black font-bold uppercase tracking-tighter">
                    {'>'} escalate_privileges
                  </button>
                )}
                {targetRole === 'admin' && (
                  <button onClick={() => handleActionClick('demote')} className="text-left px-4 py-2 text-xs text-white hover:bg-white hover:text-black font-bold uppercase tracking-tighter">
                    {'>'} demote_operator
                  </button>
                )}
                <button onClick={() => handleActionClick('transfer')} className="text-left px-4 py-2 text-xs text-orange-400 hover:bg-orange-400 hover:text-black font-bold uppercase tracking-tighter border-t border-white/10 mt-1">
                    {'>'} transfer_ownership
                </button>
                <button onClick={() => handleActionClick('ban')} className="text-left px-4 py-2 text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white font-bold uppercase tracking-tighter">
                    {'>'} ban_identity
                </button>
              </>
            )}

            {/* Si je suis Admin (ne peut bannir que les membres) */}
            {isAdmin && targetRole === 'member' && (
              <button onClick={() => handleActionClick('ban')} className="text-left px-4 py-2 text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white font-bold uppercase tracking-tighter">
                  {'>'} ban_identity
              </button>
            )}
        </>
      )}
    </div>
  );
}