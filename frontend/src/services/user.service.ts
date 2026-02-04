import { api } from "../lib/api";
import { User } from "../types/chat";

export const UserService = {
  getMe: async (): Promise<User> => {
    const response = await api.get("/me");
    
    return {
      id: 0,
      username: response.data.username,
      isOnline: true,
      isAdmin: false,
      role: "member"
    };
  }
};