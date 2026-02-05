// src/components/chat/UserList.tsx (Fichier complet)

import React from 'react';
import { User } from '../../types/chat';

interface UserListProps {
  users: User[];
  onContextMenu: (e: React.MouseEvent, type: 'channel' | 'server' | 'user', id: number) => void;
}

export default function UserList({ users, onContextMenu }: UserListProps) {
  return (
    <div className="h-full flex flex-col p-4 font-mono">
      <div className="flex items-center justify-between mb-6 border-b border-white/10 pb-2">
        <span className="text-[10px] text-gray-500 uppercase tracking-widest">Active_Operatives</span>
        <span className="text-grabuge-acid text-xs">[{users.length}]</span>
      </div>

      <div className="flex-1 overflow-y-auto space-y-4 custom-scrollbar">
        {users.map((user) => {
          const safeKey = (user.id && !isNaN(user.id)) ? user.id : `user-${user.username}`;
          
          const role = (user.role || 'member').toLowerCase();
          const roleColorClass = role === 'owner' ? 'text-grabuge-acid' : role === 'admin' ? 'text-white' : 'text-gray-500';
          const roleLabel = role === 'owner' ? 'ROOT' : role.toUpperCase();

          return (
            <div 
              key={safeKey}
              onContextMenu={(e) => onContextMenu(e, 'user', user.id)}
              className="flex items-center gap-3 group cursor-pointer"
            >
              {/* Avatar Status */}
              <div className="relative">
                <div className={`w-8 h-8 border flex items-center justify-center font-black text-xs
                  ${role === 'owner' ? 'border-grabuge-acid text-grabuge-acid' : 'border-gray-700 text-gray-500'}
                `}>
                  {user.username.substring(0, 1).toUpperCase()}
                </div>
                <div className="absolute -bottom-1 -right-1 w-2.5 h-2.5 bg-grabuge-acid border-2 border-black"></div>
              </div>

              {/* Info */}
              <div className="flex flex-col overflow-hidden">
                <span className={`text-sm truncate font-bold ${role === 'owner' ? 'text-white' : 'text-gray-400'}`}>
                  {user.username}
                </span>
                <span className={`text-[10px] uppercase font-mono leading-none ${roleColorClass}`}>
                  {roleLabel}
                </span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}