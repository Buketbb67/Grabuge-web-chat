import { useEffect, useState, useRef, useCallback } from "react";
import { io, Socket } from "socket.io-client";
import { Message } from "../types/chat";
import { MessageService } from "../services/message.service";

const SOCKET_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

export function useChatSocket(token: string | null, currentChannelId: number) {
  const [messages, setMessages] = useState<Message[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const socketRef = useRef<Socket | null>(null);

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
      if (currentChannelId) {
        socket.emit("join_channel", { channel_id: currentChannelId });
      }
    });

    socket.on("connect_error", (err) => {
      console.error("[WS] Erreur:", err.message);
      setIsConnected(false);
    });

    socket.on("disconnect", () => setIsConnected(false));
    
    socket.on("new_message", (payload: any) => {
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

    return () => {
      socket.disconnect();
    };
  }, [token]);

  useEffect(() => {
    if (!currentChannelId || !token) return;

    const loadHistoryAndJoin = async () => {
      setMessages([]); 

      try {
        const history = await MessageService.getChannelMessages(currentChannelId);
        setMessages(history);
      } catch (error) {
        console.error("Failed to load history", error);
      }

      if (socketRef.current?.connected) {
        socketRef.current.emit("join_channel", { channel_id: currentChannelId });
      }
    };

    loadHistoryAndJoin();
    
  }, [currentChannelId, token]);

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