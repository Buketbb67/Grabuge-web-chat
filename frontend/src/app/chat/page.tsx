"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";
import ChannelList from "../../components/chat/ChannelList";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";
import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel } from "../../types/chat";

const STATIC_CHANNELS: Channel[] = [
  { id: 1, name: "general", type: "public", unreadCount: 0 },
  { id: 2, name: "dev-rust", type: "public", unreadCount: 0 },
  { id: 3, name: "classified", type: "private", unreadCount: 0 },
];

const STATIC_USERS: User[] = [
  { id: 1, username: "You", isOnline: true, isAdmin: true },
  { id: 2, username: "System", isOnline: true, isAdmin: false },
];

export default function ChatPage() {
  const router = useRouter();
  const [token, setToken] = useState<string | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState(1);

  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) {
      router.push("/");
    } else {
      setToken(storedToken);
    }
  }, [router]);

  const { messages, isConnected, sendMessage } = useChatSocket(token, currentChannelId);

  const currentChannel = STATIC_CHANNELS.find(c => c.id === currentChannelId) || STATIC_CHANNELS[0];
  const currentUser = STATIC_USERS[0]; // TODO: Décoder le JWT pour avoir le vrai username

  if (!token) return null;

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden">
       {/* Top Bar */}
       <header className="h-10 border-b-3 border-grabuge-white bg-grabuge-black flex items-center justify-between px-4 shrink-0">
          <div className="flex items-center gap-2">
            <div className={`w-3 h-3 ${isConnected ? "bg-grabuge-acid" : "bg-grabuge-danger animate-pulse"}`}></div>
            <span className="font-display font-bold italic text-grabuge-white ml-2">
              GRABUGE_CLIENT v1.0 {isConnected ? "[ONLINE]" : "[CONNECTING...]"}
            </span>
          </div>
          <button 
             onClick={() => {
               localStorage.removeItem("grabuge_token");
               router.push("/");
             }}
             className="text-xs font-mono text-gray-500 hover:text-red-500"
          >
            [LOGOUT]
          </button>
       </header>

       <div className="flex-1 flex overflow-hidden">
          <ChannelList 
            channels={STATIC_CHANNELS} 
            currentChannelId={currentChannelId}
            currentUser={currentUser}
            onSelectChannel={setCurrentChannelId}
            onCreateChannel={() => alert("Coming soon via API REST")}
          />
          
          <ChatWindow 
            channel={currentChannel}
            messages={messages}
            onSendMessage={sendMessage}
          />

          <UserList users={STATIC_USERS} />
       </div>
    </main>
  );
}