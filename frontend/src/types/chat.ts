// src/types/chat.ts

export interface User {
  id: number;
  username: string;
  isOnline: boolean;
  role?: string;
  isAdmin?: boolean;
}

export interface Server {
  id: number;
  name: string;
  role?: string;
  unreadCount?: number;
  isPrivate?: boolean;
}

export interface Channel {
  id: number;
  name: string;
  type: "public" | "private";
  unreadCount?: number;
}

export interface Message {
  id: string;
  content: string;
  created_at: string;
  user_id: number;
  username: string;
  isSystem?: boolean;
}

// NOUVEAU TYPE POUR L'INVITATION
export interface Invite {
  code: string;
  expires_at: string;
}