// src/components/chat/UserList.tsx (Fichier complet)
import React from 'react';
import { User } from '../../types/chat';

interface UserListProps {
  users: User[];
  onContextMenu: (e: React.MouseEvent, type: 'channel' | 'server' | 'user', id: number) => void;
}

export default function UserList({ users, onContextMenu }: UserListProps) {
  const onlineUsers = users.filter(user => user.isOnline);
  const offlineUsers = users.filter(user => !user.isOnline);

  const renderUser = (user: User, isSectionOnline: boolean) => {
    const safeKey = user.id || `user-${user.username}`;
    const role = (user.role || 'member').toLowerCase();
    
    const roleColor = isSectionOnline 
      ? (role === 'owner' ? 'text-grabuge-acid' : role === 'admin' ? 'text-white' : 'text-gray-500')
      : 'text-gray-800';

    return (
      <div 
        key={safeKey}
        onContextMenu={(e) => onContextMenu(e, 'user', user.id)}
        className={`flex items-center gap-3 group cursor-pointer transition-all duration-500 ${isSectionOnline ? 'opacity-100' : 'opacity-40 hover:opacity-70'}`}
      >
        <div className="relative">
          <div className={`w-8 h-8 border flex items-center justify-center font-black text-xs transition-colors
            ${isSectionOnline 
              ? (role === 'owner' ? 'border-grabuge-acid text-grabuge-acid' : 'border-gray-700 text-gray-400')
              : 'border-gray-900 text-gray-800'}
          `}>
            {user.username.substring(0, 1).toUpperCase()}
          </div>
          
          {/* Indicateur de statut : Carré Acid si online, rien si offline */}
          {isSectionOnline && (
            <div className="absolute -bottom-1 -right-1 w-2.5 h-2.5 bg-grabuge-acid border-2 border-black shadow-[0_0_8px_#E6FF00]"></div>
          )}
        </div>

        <div className="flex flex-col overflow-hidden">
          <span className={`text-sm truncate font-bold transition-colors ${isSectionOnline ? 'text-white' : 'text-gray-700'}`}>
            {user.username}
          </span>
          <span className={`text-[9px] uppercase font-mono leading-none tracking-tighter ${roleColor}`}>
            {role === 'owner' ? 'ROOT_ACCESS' : role.toUpperCase()}
          </span>
        </div>
      </div>
    );
  };

  return (
    <div className="h-full flex flex-col p-4 font-mono select-none overflow-hidden">
      {/* ONLINE SECTION */}
      <div className="shrink-0 flex items-center justify-between mb-4 border-b border-grabuge-acid/20 pb-2">
        <span className="text-[10px] text-grabuge-acid uppercase font-black italic tracking-widest">Online_Operatives</span>
        <span className="text-grabuge-acid text-[10px] bg-grabuge-acid/10 px-1">{onlineUsers.length}</span>
      </div>
      
      <div className="flex-1 overflow-y-auto space-y-4 mb-6 custom-scrollbar">
        {onlineUsers.length > 0 ? (
          onlineUsers.map(u => renderUser(u, true))
        ) : (
          <div className="text-[9px] text-gray-800 uppercase italic">No_Signals_Detected</div>
        )}
      </div>

      {/* OFFLINE SECTION */}
      <div className="shrink-0 flex items-center justify-between mb-4 border-b border-white/5 pb-2">
        <span className="text-[10px] text-gray-600 uppercase font-bold tracking-widest">Offline_Units</span>
        <span className="text-gray-600 text-[10px]">{offlineUsers.length}</span>
      </div>

      <div className="overflow-y-auto space-y-4 custom-scrollbar">
        {offlineUsers.length > 0 ? (
          offlineUsers.map(u => renderUser(u, false))
        ) : (
          <div className="text-[9px] text-gray-800 uppercase italic">Zero_Units_Stored</div>
        )}
      </div>
    </div>
  );
}