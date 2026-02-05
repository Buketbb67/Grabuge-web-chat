export interface User {
  id: number;
  username: string;
  isOnline: boolean;
  isAdmin?: boolean;
  role?: string; // 'Owner', 'Admin', 'Member'
}

export interface Message {
  id: string;
  content: string;
  created_at: string;
  user_id: number;
  username: string;
  isSystem?: boolean;
}

export interface Channel {
  id: number;
  name: string;
  type: "public" | "private";
  unreadCount: 0;
}

export interface Server {
  id: number;
  name: string;
  role?: string;
  unreadCount: 0;
  isPrivate?: boolean;
}