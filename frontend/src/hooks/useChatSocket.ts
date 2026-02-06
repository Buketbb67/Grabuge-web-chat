import { useEffect, useState, useRef, useCallback } from "react";
import { io, Socket } from "socket.io-client";
import { Message } from "../types/chat";
import { MessageService } from "../services/message.service";
import { API_URL } from "../config";

const SOCKET_URL = API_URL;

// On ajoute un callback optionnel pour notifier le changement de statut
export function useChatSocket(
  token: string | null, 
  currentChannelId: number,
  onUserStatusChange?: (userId: number, isOnline: boolean) => void
) {
  const [messages, setMessages] = useState<Message[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const [isTyping, setIsTyping] = useState(false);

  const socketRef = useRef<Socket | null>(null);
  const typingTimeoutRef = useRef<NodeJS.Timeout | null>(null);

  useEffect(() => {
    if (!token) return;

    const socket = io(SOCKET_URL, {
      query: { token },
      transports: ["websocket"],
      reconnectionAttempts: 5,
    });

    socketRef.current = socket;

    socket.on("connect", () => {
      setIsConnected(true);
      if (currentChannelId) socket.emit("join_channel", { channel_id: currentChannelId });
    });

    socket.on("connect_error", (err) => {
      console.error("[WS] Erreur:", err.message);
      setIsConnected(false);
    });

    socket.on("disconnect", () => setIsConnected(false));

    // --- NOUVEAUX LISTENERS POUR LE STATUT ---
    
    // Quand un utilisateur se connecte
    socket.on("user_connected", (payload: { user_id: number }) => {
      console.log(`[📡 SIGNAL] Operative ${payload.user_id} is now ONLINE`);
      if (onUserStatusChange) onUserStatusChange(payload.user_id, true);
    });

    // Quand un utilisateur se déconnecte
    socket.on("user_disconnected", (payload: { user_id: number }) => {
      console.log(`[📴 SIGNAL] Operative ${payload.user_id} went OFFLINE`);
      if (onUserStatusChange) onUserStatusChange(payload.user_id, false);
    });

    // ----------------------------------------

    socket.on("new_message", (payload: any) => {
      setIsTyping(false);
      const newMessage: Message = {
        id: payload.id,
        content: payload.content,
        created_at: payload.created_at,
        user_id: payload.user_id,
        username: payload.username || `User_${payload.user_id}`,
        isSystem: payload.user_id === 0,
      };
      setMessages((prev) => [...prev, newMessage]);
    });

    socket.on("user_typing", (incomingChannelId: number) => {
      if (Number(incomingChannelId) === Number(currentChannelId)) {
        setIsTyping(true);
        if (typingTimeoutRef.current) clearTimeout(typingTimeoutRef.current);
        typingTimeoutRef.current = setTimeout(() => setIsTyping(false), 3000);
      }
    });

    return () => {
      socket.disconnect();
    };
  }, [token, currentChannelId, onUserStatusChange]); // Ajout de la dépendance

  useEffect(() => {
    if (!currentChannelId || !token) return;
    const load = async () => {
      setMessages([]);
      setIsTyping(false);
      try {
        const history = await MessageService.getChannelMessages(currentChannelId);
        setMessages(history);
      } catch (e) { console.error(e); }
      if (socketRef.current?.connected) {
        socketRef.current.emit("join_channel", { channel_id: currentChannelId });
      }
    };
    load();
  }, [currentChannelId, token]);

  const sendMessage = useCallback((content: string) => {
    if (socketRef.current?.connected) {
      socketRef.current.emit("send_message", {
        channel_id: currentChannelId,
        content: content,
      });
    }
  }, [currentChannelId]);

  const sendTyping = useCallback(() => {
    if (socketRef.current?.connected) {
      socketRef.current.emit("typing_start", { channel_id: currentChannelId });
    }
  }, [currentChannelId]);

  const deleteMessage = async (messageId: string) => {
    if (!messageId) return;
    const previousMessages = [...messages];
    setMessages((prev) => prev.filter((m) => m.id !== messageId));
    try {
      await MessageService.deleteMessage(messageId);
    } catch (e: any) {
      setMessages(previousMessages);
      console.error("[❌ API ERROR]", e.response?.data || e.message);
    }
  };

  return {
    socket: socketRef.current,
    isConnected,
    messages,
    sendMessage,
    isTyping,
    sendTyping,
    deleteMessage,
  };
}