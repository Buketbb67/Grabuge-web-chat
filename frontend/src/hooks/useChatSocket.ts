import { useEffect, useState, useRef, useCallback } from "react";
import { io, Socket } from "socket.io-client";
import { Message } from "../types/chat";

const SOCKET_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

export function useChatSocket(token: string | null, currentChannelId: number) {
  const [messages, setMessages] = useState<Message[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const socketRef = useRef<Socket | null>(null);

  // 1. Connexion / Déconnexion
  useEffect(() => {
    if (!token) return;

    // On passe le token en query param pour éviter les soucis de version socketioxide
    const socket = io(SOCKET_URL, {
      query: { token },
      transports: ["websocket"],
      reconnectionAttempts: 5,
    });

    socketRef.current = socket;

    socket.on("connect", () => {
      setIsConnected(true);
      console.log(`[WS] Connecté. Join channel ${currentChannelId}`);
      socket.emit("join_channel", { channel_id: currentChannelId });
    });

    socket.on("disconnect", () => setIsConnected(false));
    
    // Écoute des nouveaux messages
    socket.on("new_message", (payload: any) => {
      // Mapping des données brutes vers notre type Message
      const newMessage: Message = {
        id: payload.id,
        content: payload.content,
        created_at: payload.created_at,
        user_id: payload.user_id,
        username: payload.username || `User_${payload.user_id}`,
        isSystem: payload.user_id === 0, // ID 0 réservé au bot
      };

      setMessages((prev) => [...prev, newMessage]);
    });

    return () => {
      socket.disconnect();
    };
  }, [token]);

  // 2. Gestion du changement de channel
  useEffect(() => {
    if (socketRef.current?.connected) {
      setMessages([]); // On clean l'historique visuel
      socketRef.current.emit("join_channel", { channel_id: currentChannelId });
    }
  }, [currentChannelId]);

  // 3. Fonction d'envoi de message (stable)
  const sendMessage = useCallback((content: string) => {
    if (socketRef.current?.connected) {
      socketRef.current.emit("send_message", {
        channel_id: currentChannelId,
        content: content,
      });
    }
  }, [currentChannelId]);

  return {
    socket: socketRef.current,
    isConnected,
    messages,
    sendMessage,
  };
}