import { api } from "../lib/api";
import { Server, User } from "../types/chat";

export const ServerService = {
  // GET /servers/user/{id}
  getUserServers: async (userId: number): Promise<Server[]> => {
    // On type la réponse <any[]> car on sait que le format brut est différent
    const response = await api.get<any[]>(`/servers/user/${userId}`);
    
    return response.data.map(item => ({
      id: item.id_serv,    
      name: item.name,
      role: item.role,
      unreadCount: 0,
      isPrivate: false     
    }));
  },

  // POST /servers
  createServer: async (name: string): Promise<Server> => {
    const response = await api.post<number>("/servers", { name });
    // Le backend renvoie juste l'ID (i32) dans create_server
    
    return {
      id: response.data, // L'ID brut
      name: name,
      role: 'owner',     // Le créateur est forcément owner
      unreadCount: 0
    };
  },
  getServerMembers: async (serverId: number): Promise<User[]> => {
    // Appelle la route définie dans server_handler.rs
    const response = await api.get<{ members: any[] }>(`/servers/${serverId}/members`);
    
    // Note: server_handler.rs ne renvoie que { username, role } pour l'instant, pas l'ID.
    // On va générer un ID temporaire ou utiliser 0 car c'est juste pour l'affichage.
    return response.data.members.map((m, index) => ({
      id: index + 1000, // ID fictif car le back ne l'envoie pas encore dans cette route
      username: m.username,
      isOnline: true, // On suppose qu'ils sont là pour l'instant
      role: m.role,   // "Owner", "Admin", etc.
      isAdmin: m.role === "Owner" || m.role === "Admin"
    }));
  }
};