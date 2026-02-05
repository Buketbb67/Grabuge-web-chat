import { api } from "../lib/api";
import { Server, User } from "../types/chat";

export const ServerService = {
  getUserServers: async (userId: number): Promise<Server[]> => {
    const response = await api.get<any[]>(`/servers/user/${userId}`);
    return response.data.map(item => ({
      id: item.id_serv,
      name: item.name,
      role: item.role,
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
    return response.data.members.map((m, index) => ({
      id: index + 1000, // ID Temporaire UI
      username: m.username,
      isOnline: true, 
      role: m.role,   
      isAdmin: m.role === "Owner" || m.role === "Admin"
    }));
  },

  deleteServer: async (serverId: number): Promise<void> => {
    await api.delete(`/servers/${serverId}`);
  },

  renameServer: async (serverId: number, newName: string): Promise<void> => {
    await api.put(`/servers/${serverId}`, { name: newName });
  },


  joinServer: async (serverId: number): Promise<void> => {
    await api.post(`/servers/${serverId}/join`, {});
  },

  leaveServer: async (serverId: number): Promise<void> => {
    await api.delete(`/servers/${serverId}/leave`);
  },

  // Modifier le rôle (Admin, Member, Banned)
  updateMemberRole: async (serverId: number, userId: number, newRole: string): Promise<void> => {
    await api.put(`/servers/${serverId}/members/${userId}`, { role: newRole });
  }
};