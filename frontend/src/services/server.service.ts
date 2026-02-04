import { api } from "../lib/api";
import { Server } from "../types/chat";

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

  // ... autres méthodes si besoin
};