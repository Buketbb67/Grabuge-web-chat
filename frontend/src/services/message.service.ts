import { api } from "../lib/api";
import { Message } from "../types/chat";

export const MessageService = {
  getChannelMessages: async (channelId: number): Promise<Message[]> => {
    const response = await api.get<any[]>(`/channels/${channelId}/messages`);
    return response.data.map((msg) => ({
      id: msg.id_message.toString(),
      content: msg.message,
      created_at: msg.send_date,
      user_id: msg.id_expeditor,
      username: msg.username || `User_${msg.id_expeditor}`,
      isSystem: false,
    }));
  },

  deleteMessage: async (messageId: string): Promise<void> => {
    await api.delete(`/messages/${messageId}`);
  }
};