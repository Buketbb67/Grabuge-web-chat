import { api } from "../lib/api";
import { Channel } from "../types/chat";

export const ChannelService = {
  // GET /servers/{serverId}/channels
  getServerChannels: async (serverId: number): Promise<Channel[]> => {
    const response = await api.get<any[]>(`/servers/${serverId}/channels`);
    
    return response.data.map((item) => ({
      id: item.id_channel,
      name: item.name,
      type: "public",
      unreadCount: 0
    }));
  },

  // POST /servers/{serverId}/channels
  createChannel: async (serverId: number, name: string): Promise<Channel> => {
    const response = await api.post<number>(`/servers/${serverId}/channels`, { 
      name 
    });
    
    return {
      id: response.data,
      name: name,
      type: "public",
      unreadCount: 0
    };
  }
};