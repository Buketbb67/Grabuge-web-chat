// src/services/server.service.ts
import { api } from "../lib/api";
import { Server, User, Invite } from "../types/chat"; // Importe Invite

export const ServerService = {
  getUserServers: async (userId: number): Promise<Server[]> => {
    const response = await api.get<any[]>("/servers/user");
    return response.data.map((item) => ({
      id: item.id_serv,
      name: item.name,
      role: (item.role || "member").toLowerCase(),
      unreadCount: 0,
      isPrivate: false,
    }));
  },

  createServer: async (name: string): Promise<Server> => {
    const response = await api.post<number>("/servers", { name });
    return { id: response.data, name, role: "owner", unreadCount: 0 };
  },

  getServerMembers: async (serverId: number): Promise<User[]> => {
    const response = await api.get<{ members: any[] }>(`/servers/${serverId}/members`);
    
    return response.data.members.map((m) => {
      const role = (m.role || "member").toLowerCase();
      return {
        id: Number(m.id_user || m.id || m.user_id),
        username: m.username,
        isOnline: true,
        role: role,
        isAdmin: role === "owner" || role === "admin"
      };
    });
  },

  getUserRole: async (serverId: number, userId: number): Promise<string> => {
      try {
          const response = await api.get<string | { role: string }>(`/servers/${serverId}/members/${userId}`);
          
          if (typeof response.data === 'string') {
              return response.data;
          }
          if (typeof response.data === 'object' && response.data.role) {
              return response.data.role;
          }
          return "member";
      } catch (e) {
          console.error("Erreur getUserRole", e);
          return "member";
      }
  },

  // MODIFICATION ICI : Retourne un objet Invite
  createInvite: async (serverId: number): Promise<Invite> => {
    const response = await api.post<Invite>(`/servers/${serverId}/invite`, {});
    return response.data;
  },

  joinServerByInvite: async (inviteCode: string): Promise<void> => {
    await api.post("/servers/join", { code: inviteCode });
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
  }
};