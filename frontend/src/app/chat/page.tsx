"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Logique
import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat";

// Composants
import SidebarNavigation from "../../components/chat/SidebarNavigation";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";

// Nouveaux Composants UI
import Modal from "../../components/ui/Modal";
import ContextMenu, { ContextMenuPosition } from "../../components/ui/ContextMenu";
import Input from "../../components/ui/Input"; // On réutilise ton Input existant

// Mock Data
const STATIC_CHANNELS: Channel[] = [
  { id: 1, name: "general", type: "public", unreadCount: 0 },
  { id: 2, name: "dev-rust", type: "public", unreadCount: 0 },
  { id: 3, name: "classified", type: "private", unreadCount: 0 },
];
const STATIC_USERS_LIST: User[] = [
  { id: 0, username: "System", isOnline: true, isAdmin: true },
];
const STATIC_SERVERS: Server[] = [
  { id: 101, name: "Grabuge HQ", unreadCount: 0 },
  { id: 102, name: "Rustacean Station", unreadCount: 2 },
  { id: 103, name: "Underground", unreadCount: 0, isPrivate: true },
];

export default function ChatPage() {
  const router = useRouter();
  
  // -- STATES PRINCIPAUX --
  const [token, setToken] = useState<string | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState(1);
  const [currentServerId, setCurrentServerId] = useState(101);
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);

  // -- STATES INTERFACE (Modales & Menu) --
  const [isCreateChannelOpen, setIsCreateChannelOpen] = useState(false);
  const [isCreateServerOpen, setIsCreateServerOpen] = useState(false);
  const [isRenameOpen, setIsRenameOpen] = useState(false);
  
  // State pour le texte des inputs
  const [inputValue, setInputValue] = useState("");
  
  // State pour le menu contextuel (position et cible)
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  // -- AUTH --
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
        isAdmin: true // TODO: Récupérer le vrai rôle
      });
    } catch (e) {
      console.error(e);
      router.push("/");
    }
  }, [router]);

  const { messages, isConnected, sendMessage } = useChatSocket(token, currentChannelId);
  const currentChannel = STATIC_CHANNELS.find(c => c.id === currentChannelId) || STATIC_CHANNELS[0];

  // -- HANDLERS ACTIONS --

  // Ouverture du Context Menu
  const handleContextMenu = (e: React.MouseEvent, type: 'channel' | 'server', id: number) => {
    e.preventDefault(); // Bloque le menu natif
    setContextMenu({
      x: e.pageX,
      y: e.pageY,
      type,
      id
    });
  };

  // Actions du Context Menu
  const handleContextMenuAction = (action: 'rename' | 'delete', id: number, type: 'channel' | 'server') => {
    setContextMenu(null); // Ferme le menu

    if (action === 'delete') {
      if (window.confirm(`CONFIRM_DELETION: Are you sure you want to delete ${type} ${id}?`)) {
        console.log(`[API] Deleting ${type} ${id}`);
        // TODO: Call API delete
      }
    } else if (action === 'rename') {
      console.log(`[UI] Opening rename modal for ${type} ${id}`);
      setInputValue(""); // Reset input
      setIsRenameOpen(true);
      // Note: Dans une vraie app, on stockerait l'ID cible dans un state pour savoir quoi renommer
    }
  };

  // Création Channel
  const handleCreateChannel = () => {
    if (!inputValue.trim()) return;
    console.log(`[API] Creating channel: ${inputValue} on server ${currentServerId}`);
    setIsCreateChannelOpen(false);
    setInputValue("");
    // TODO: Call API create channel
  };

  // Création Serveur
  const handleCreateServer = () => {
    if (!inputValue.trim()) return;
    console.log(`[API] Creating server: ${inputValue}`);
    setIsCreateServerOpen(false);
    setInputValue("");
    // TODO: Call API create server
  };

  if (!token) return null;

  return (
    // On ferme le context menu si on clique n'importe où ailleurs
    <main 
      className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white"
      onClick={() => setContextMenu(null)}
    >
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
          
          {/* Sidebar Gauche */}
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={STATIC_SERVERS}
              channels={STATIC_CHANNELS} 
              currentUser={currentUser}
              currentServerId={currentServerId}
              currentChannelId={currentChannelId}
              onSelectServer={setCurrentServerId}
              onSelectChannel={setCurrentChannelId}
              // Gestion des modales
              onCreateChannel={() => { setInputValue(""); setIsCreateChannelOpen(true); }}
              onCreateServer={() => { setInputValue(""); setIsCreateServerOpen(true); }}
              // Gestion du clic droit
              onContextMenu={handleContextMenu}
            />
          </aside>
          
          {/* Chat Central */}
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

       {/* --- MODALES --- */}

       {/* 1. Modal Création Channel */}
       <Modal
         isOpen={isCreateChannelOpen}
         onClose={() => setIsCreateChannelOpen(false)}
         title="NEW_FREQUENCY"
         onConfirm={handleCreateChannel}
         confirmLabel="CREATE"
       >
         <div className="space-y-4">
           <p className="font-mono text-sm text-gray-400">Enter channel designation:</p>
           <Input 
             autoFocus
             placeholder="e.g. general-chat"
             value={inputValue}
             onChange={(e) => setInputValue(e.target.value)}
             className="w-full"
           />
         </div>
       </Modal>

       {/* 2. Modal Création Serveur */}
       <Modal
         isOpen={isCreateServerOpen}
         onClose={() => setIsCreateServerOpen(false)}
         title="DEPLOY_SERVER"
         onConfirm={handleCreateServer}
         confirmLabel="DEPLOY"
       >
         <div className="space-y-4">
           <p className="font-mono text-sm text-gray-400">Server Identity Name:</p>
           <Input 
             autoFocus
             placeholder="e.g. The Underground"
             value={inputValue}
             onChange={(e) => setInputValue(e.target.value)}
             className="w-full"
           />
         </div>
       </Modal>

       {/* 3. Modal Renommer (Générique) */}
       <Modal
         isOpen={isRenameOpen}
         onClose={() => setIsRenameOpen(false)}
         title="RENAME_ENTITY"
         onConfirm={() => { console.log(`[API] Renamed to ${inputValue}`); setIsRenameOpen(false); }}
         confirmLabel="UPDATE"
       >
         <div className="space-y-4">
           <p className="font-mono text-sm text-gray-400">Enter new designation:</p>
           <Input 
             autoFocus
             placeholder="New name..."
             value={inputValue}
             onChange={(e) => setInputValue(e.target.value)}
             className="w-full"
           />
         </div>
       </Modal>

       {/* --- MENU CONTEXTUEL --- */}
       <ContextMenu 
         position={contextMenu}
         onClose={() => setContextMenu(null)}
         onAction={handleContextMenuAction}
       />

    </main>
  );
}