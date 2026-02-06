// src/hooks/useServerRole.ts
import { useState, useEffect, useMemo } from 'react';
import { Server, User } from '../types/chat';
import { ServerService } from '../services/server.service';

export function useServerRole(serverId: number | null, currentUser: User | undefined, members: User[]) {
  const [role, setRole] = useState<string>('member');

  useEffect(() => {
    if (!serverId || !currentUser) {
      setRole('member');
      return;
    }

    // Stratégie 1 : Chercher dans la liste des membres déjà chargée (très rapide)
    const me = members.find(m => m.id === currentUser.id);
    if (me && me.role) {
      setRole(me.role.toLowerCase());
    } else {
      // Stratégie 2 : Secours (Fallback) - Demander directement au serveur
      ServerService.getUserRole(serverId, currentUser.id).then(r => {
        setRole(r.toLowerCase());
      });
    }
  }, [serverId, currentUser, members]);

  // Helpers pour simplifier le code dans page.tsx
  const permissions = useMemo(() => ({
    isOwner: role === 'owner',
    isAdmin: role === 'admin' || role === 'owner',
    isMember: role === 'member',
    role: role
  }), [role]);

  return permissions;
}