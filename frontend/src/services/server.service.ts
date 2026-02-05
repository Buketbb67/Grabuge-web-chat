import { api } from "../lib/api";
import { Server, User } from "../types/chat";

export const ServerService = {
  // 1. Récupérer les serveurs de l'utilisateur (Confirmé: /servers/user sans ID)
  getUserServers: async (userId: number): Promise<Server[]> => {
    const response = await api.get<any[]>("/servers/user"); 
    
    return response.data.map(item => ({
      id: item.id_serv,
      name: item.name,
      role: (item.role || "member").toLowerCase(), 
      unreadCount: 0,
      isPrivate: false
    }));
  },

  createServer: async (name: string): Promise<Server> => {
    const response = await api.post<number>("/servers", { name });
    return { id: response.data, name: name, role: 'owner', unreadCount: 0 };
  },

  getServerMembers: async (serverId: number): Promise<User[]> => {
    const response = await api.get<{ members: any[] }>(`/servers/${serverId}/members`);
    return response.data.members.map((m) => ({
      id: Number(m.id_user || m.id || m.user_id || 0), 
      username: m.username,
      isOnline: true, 
      role: m.role || "member",   
      isAdmin: (m.role?.toLowerCase() === "owner" || m.role?.toLowerCase() === "admin")
    }));
  },

  // --- NOUVEAU : On utilise la route dédiée pour le rôle ---
  getUserRole: async (serverId: number, userId: number): Promise<string> => {
      try {
          // Route: GET /servers/{id}/members/{user_id}
          // On suppose que le back renvoie un objet JSON { "role": "admin" } ou juste une string
          const response = await api.get<{ role: string } | string>(`/servers/${serverId}/members/${userId}`);
          
          if (typeof response.data === 'string') return response.data;
          return response.data.role || "member";
      } catch (e) {
          console.error("Erreur récupération rôle", e);
          return "member";
      }
  },

  // --- NOUVEAU : Création d'invitation ---
  createInvite: async (serverId: number): Promise<string> => {
    // Route: POST /servers/{server_id}/invite
    const response = await api.post<{ code: string } | string>(`/servers/${serverId}/invite`);
    
    // Gestion souple selon si le back renvoie { "code": "XYZ" } ou juste "XYZ"
    if (typeof response.data === 'string') return response.data;
    return response.data.code || "ERROR"; 
  },

  joinServerByInvite: async (inviteCode: string): Promise<void> => {
    await api.post(`/servers/join`, { code: inviteCode }); // Correction basée sur la route /join ligne 67
  },

  deleteServer: async (serverId: number): Promise<void> => {
    await api.delete(`/servers/${serverId}`);
  },

  renameServer: async (serverId: number, newName: string): Promise<void> => {
    await api.put(`/servers/${serverId}`, { name: newName });
  },

  leaveServer: async (serverId: number): Promise<void> => {
    await api.delete(`/servers/${serverId}/leave`);
  },

  updateMemberRole: async (serverId: number, userId: number, newRole: string): Promise<void> => {
    // Route: PUT /servers/{id}/members/{user_id} (Ligne 70)
    await api.put(`/servers/${serverId}/members/${userId}`, { role: newRole });
  }
};