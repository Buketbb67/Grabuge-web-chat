// src/types/chat.ts

// Structure d'un message tel que reçu par le socket (models.rs)
export interface Message {
  id: string;        // UUID généré par le back
  content: string;
  created_at: string;
  user_id: number;
  username: string;  // Le pseudo ajouté par ton middleware Rust
  isSystem?: boolean; // Calculé côté front si user_id === 0
}

// Structure d'un utilisateur (DB)
export interface User {
  id: number;
  username: string;
  isOnline: boolean;
  isAdmin?: boolean;
}

// Structure d'un channel (DB)
export interface Channel {
  id: number;
  name: string;
  type: 'public' | 'private';
  unreadCount?: number;
}
// Structure d'un serveur (DB)
export interface Server {
  id: number;
  name: string;
  icon?: string; // Pour l'affichage futur d'une icône
  unreadCount?: number;
  isPrivate?: boolean;
}