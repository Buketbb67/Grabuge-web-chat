import { api } from "../lib/api";
import { Server, User } from "../types/chat";

export const ServerService = {
  getUserServers: async (userId: number): Promise<Server[]> => {
    const response = await api.get<any[]>(`/servers/user/${userId}`);
    return response.data.map(item => ({
      id: item.id_serv,
      name: item.name,
      role: item.role || "member", 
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
    
    // DEBUG: Voir ce que le back envoie exactement
    console.log(`MEMBERS OF SERVER ${serverId}:`, response.data.members);

    return response.data.members.map((m) => ({
      // FIX: On gère tous les cas possibles de nommage d'ID
      id: Number(m.id_user || m.id || m.user_id || 0), 
      
      username: m.username,
      isOnline: true, 
      role: m.role,   
      isAdmin: m.role?.toLowerCase() === "owner" || m.role?.toLowerCase() === "admin"
    }));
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
    await api.put(`/servers/${serverId}/members/${userId}`, { role: newRole });
  },

  createInvite: async (serverId: number): Promise<string> => {
    const response = await api.post<string>(`/servers/${serverId}/invite`);
    return response.data; 
  },

  joinServerByInvite: async (inviteCode: string): Promise<void> => {
    await api.post(`/invites/join`, { code: inviteCode });
  }
};