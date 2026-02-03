"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Logique
import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat"; // Ajout de Server ici

// Composants
import SidebarNavigation from "../../components/chat/SidebarNavigation"; // Notre nouveau composant
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";

const STATIC_CHANNELS: Channel[] = [
  { id: 1, name: "general", type: "public", unreadCount: 0 },
  { id: 2, name: "dev-rust", type: "public", unreadCount: 0 },
  { id: 3, name: "classified", type: "private", unreadCount: 0 },
];

const STATIC_USERS_LIST: User[] = [
  { id: 0, username: "System", isOnline: true, isAdmin: true },
];

// NOUVEAU : Mock Data pour les serveurs
const STATIC_SERVERS: Server[] = [
  { id: 101, name: "Grabuge HQ", unreadCount: 0 },
  { id: 102, name: "Rustacean Station", unreadCount: 2 },
  { id: 103, name: "Underground", unreadCount: 0, isPrivate: true },
];

export default function ChatPage() {
  const router = useRouter();
  
  // -- STATES --
  const [token, setToken] = useState<string | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState(1);
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);
  
  // LE FIX EST ICI : Déclaration de la variable manquante
  const [currentServerId, setCurrentServerId] = useState(101); 

  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) {
      router.push("/");
      return;
    }
    setToken(storedToken);

    try {
      const base64Url = storedToken.split('.')[1];
      const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
      const jsonPayload = decodeURIComponent(window.atob(base64).split('').map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)).join(''));
      const payload = JSON.parse(jsonPayload);

      setCurrentUser({
        id: parseInt(payload.sub),
        username: payload.username || `User_${payload.sub}`,
        isOnline: true,
        isAdmin: true
      });
    } catch (e) {
      console.error(e);
      router.push("/");
    }
  }, [router]);

  const { messages, isConnected, sendMessage } = useChatSocket(token, currentChannelId);
  const currentChannel = STATIC_CHANNELS.find(c => c.id === currentChannelId) || STATIC_CHANNELS[0];

  if (!token) return null;

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white">
       {/* HEADER */}
       <header className="h-12 border-b-3 border-grabuge-white bg-grabuge-black flex items-center justify-between px-4 shrink-0 z-20 relative">
          <div className="flex items-center gap-3">
            <div className={`w-3 h-3 border border-black ${isConnected ? "bg-grabuge-acid shadow-[0_0_10px_#E6FF00]" : "bg-grabuge-danger animate-pulse"}`}></div>
            <h1 className="font-display font-black italic text-xl tracking-tighter ml-1">
              GRABUGE<span className="text-grabuge-acid">_CLIENT</span> <span className="text-xs font-mono font-normal opacity-50 not-italic">v1.0</span>
            </h1>
          </div>
          
          <div className="flex items-center gap-6">
            <div className="hidden md:flex flex-col items-end leading-none">
              <span className="font-mono text-[10px] text-gray-500">LOGGED_AS</span>
              <span className="font-mono text-sm font-bold text-grabuge-white">{currentUser?.username}</span>
            </div>
            <button 
               onClick={() => { localStorage.removeItem("grabuge_token"); router.push("/"); }}
               className="font-mono text-xs text-grabuge-danger hover:bg-grabuge-danger hover:text-white px-2 py-1 border border-transparent hover:border-grabuge-danger transition-all"
            >
              [LOGOUT]
            </button>
          </div>
       </header>

       {/* LAYOUT PRINCIPAL */}
       <div className="flex-1 flex overflow-hidden">
          
          {/* Sidebar Gauche avec la Navigation 3D */}
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={STATIC_SERVERS}
              channels={STATIC_CHANNELS} 
              currentUser={currentUser}
              currentServerId={currentServerId}
              currentChannelId={currentChannelId}
              onSelectServer={setCurrentServerId}
              onSelectChannel={setCurrentChannelId}
              onCreateChannel={() => alert("CREATE CHANNEL MODAL")}
              onCreateServer={() => alert("CREATE SERVER MODAL")}
            />
          </aside>
          
          {/* Fenêtre Centrale */}
          <section className="flex-1 min-w-0 flex flex-col">
            <ChatWindow 
              channel={currentChannel}
              messages={messages}
              onSendMessage={sendMessage}
            />
          </section>

          {/* Sidebar Droite */}
          <aside className="w-64 shrink-0 hidden lg:block">
            <UserList users={currentUser ? [currentUser, ...STATIC_USERS_LIST] : STATIC_USERS_LIST} />
          </aside>
       </div>
    </main>
  );
}