// src/types/chat.ts

export interface User {
  id: number;
  username: string;
  isOnline: boolean;
  isAdmin?: boolean;
}

export interface Channel {
  id: number;
  name: string;
  type: 'public' | 'private';
  unreadCount?: number;
}

export interface Message {
  id: string;
  channelId: number;
  author: string;
  content: string;
  timestamp: string;
  isSystem?: boolean;
}