import { useEffect, useState, useRef } from "react";
import { io, Socket } from "socket.io-client";
import { Message } from "../types/chat";

export function useChatSocket(token: string | null, currentChannelId: number) {
  const [messages, setMessages] = useState<Message[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const socketRef = useRef<Socket | null>(null);

  useEffect(() => {
    if (!token) return;

    const socket = io(process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000", {
      auth: { token: `Bearer ${token}` },
    });

    socketRef.current = socket;

    socket.on("connect", () => {
      setIsConnected(true);
      socket.emit("join_channel", { channel_id: currentChannelId });
    });

    socket.on("disconnect", () => {
      setIsConnected(false);
    });

    socket.on("new_message", (payload: any) => {
      
      const newMessage: Message = {
        id: payload.id,
        channelId: currentChannelId,
        author: `User_${payload.user_id}`, 
        content: payload.content,
        timestamp: new Date(payload.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
        isSystem: false
      };

      setMessages((prev) => [...prev, newMessage]);
    });

    return () => {
      socket.disconnect();
    };
  }, [token]); 

  useEffect(() => {
    if (socketRef.current && isConnected) {
      setMessages([]); 
      socketRef.current.emit("join_channel", { channel_id: currentChannelId });
    }
  }, [currentChannelId, isConnected]);

  const sendMessage = (content: string) => {
    if (socketRef.current) {
      const payload = {
        channel_id: currentChannelId,
        content: content
      };
      socketRef.current.emit("send_message", payload);
    }
  };

  return { socket: socketRef.current, isConnected, messages, sendMessage };
}