"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Services (NOUVEAU)
import { ServerService } from "../../services/server.service";
import { ChannelService } from "../../services/channel.service";

// ... autres imports (hooks, types, components) ...
import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat";
import SidebarNavigation from "../../components/chat/SidebarNavigation";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";
import Modal from "../../components/ui/Modal";
import ContextMenu, { ContextMenuPosition } from "../../components/ui/ContextMenu";
import Input from "../../components/ui/Input";

// On supprime STATIC_DATA, on garde juste des valeurs vides par défaut
const DEFAULT_USER: User = { id: 0, username: "System", isOnline: true, isAdmin: false };

export default function ChatPage() {
  const router = useRouter();
  
  // -- STATES --
  const [token, setToken] = useState<string | null>(null);
  
  // Données dynamiques (plus de static)
  const [servers, setServers] = useState<Server[]>([]);
  const [channels, setChannels] = useState<Channel[]>([]);
  
  // Sélections
  const [currentServerId, setCurrentServerId] = useState<number | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState<number | null>(null);
  
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);

  // ... States UI (Modales, Menu) inchangés ...
  const [isCreateChannelOpen, setIsCreateChannelOpen] = useState(false);
  const [isCreateServerOpen, setIsCreateServerOpen] = useState(false);
  const [isRenameOpen, setIsRenameOpen] = useState(false);
  const [inputValue, setInputValue] = useState("");
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  // 1. INIT & AUTH & LOAD SERVERS
  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) { router.push("/"); return; }
    setToken(storedToken);

    try {
      // Décodage token
      const base64Url = storedToken.split('.')[1];
      const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
      const jsonPayload = decodeURIComponent(window.atob(base64).split('').map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)).join(''));
      const payload = JSON.parse(jsonPayload);
      
      const userId = parseInt(payload.sub);
      const user = {
        id: userId,
        username: payload.username || `User_${userId}`,
        isOnline: true,
        isAdmin: true // À ajuster plus tard avec l'API /me
      };
      setCurrentUser(user);

      // CHARGEMENT DES DONNÉES RÉELLES
      loadUserData(userId);

    } catch (e) {
      console.error(e);
      router.push("/");
    }
  }, [router]);

  // Fonction pour charger les serveurs
  const loadUserData = async (userId: number) => {
    try {
      const userServers = await ServerService.getUserServers(userId);
      setServers(userServers);
      
      // Si on a des serveurs, on sélectionne le premier par défaut
      if (userServers.length > 0) {
        const firstServer = userServers[0];
        setCurrentServerId(firstServer.id);
        // On chargera les channels de ce serveur via le useEffect ci-dessous
      }
    } catch (error) {
      console.error("Failed to load servers", error);
    }
  };

  // 2. CHARGEMENT DES CHANNELS (Quand le serveur change)
  useEffect(() => {
    if (!currentServerId) return;

    const loadChannels = async () => {
      try {
        const serverChannels = await ChannelService.getServerChannels(currentServerId);
        setChannels(serverChannels);
        
        // Sélectionne le premier channel s'il y en a
        if (serverChannels.length > 0) {
          setCurrentChannelId(serverChannels[0].id);
        } else {
          setCurrentChannelId(null);
        }
      } catch (error) {
        console.error("Failed to load channels", error);
        setChannels([]);
      }
    };

    loadChannels();
  }, [currentServerId]);

  // Socket Hook (Connecté au channel réel)
  const { messages, isConnected, sendMessage } = useChatSocket(token, currentChannelId || 0);
  
  const currentChannel = channels.find(c => c.id === currentChannelId) || channels[0];

  // -- HANDLERS API --

  // Création Serveur (Connecté à l'API)
  const handleCreateServer = async () => {
    if (!inputValue.trim() || !currentUser) return;
    
    try {
      const newServer = await ServerService.createServer(inputValue);
      setServers([...servers, newServer]); // Mise à jour optimiste/locale
      setCurrentServerId(newServer.id); // On switch dessus
      
      setIsCreateServerOpen(false);
      setInputValue("");
    } catch (error) {
      console.error("Failed to create server", error);
      alert("Error creating server");
    }
  };

  // Création Channel (Connecté à l'API)
  const handleCreateChannel = async () => {
    if (!inputValue.trim() || !currentServerId) return;

    try {
      const newChannel = await ChannelService.createChannel(currentServerId, inputValue);
      setChannels([...channels, newChannel]);
      setCurrentChannelId(newChannel.id);
      
      setIsCreateChannelOpen(false);
      setInputValue("");
    } catch (error) {
      console.error("Failed to create channel", error);
      alert("Error creating channel");
    }
  };

  // ... (Reste des handlers ContextMenu inchangés) ...
  const handleContextMenu = (e: React.MouseEvent, type: 'channel' | 'server', id: number) => {
     e.preventDefault();
     setContextMenu({ x: e.pageX, y: e.pageY, type, id });
  };
  const handleContextMenuAction = (action: 'rename' | 'delete', id: number, type: 'channel' | 'server') => {
    setContextMenu(null);
    console.log("Action TODO:", action, type, id);
    // TODO: Implémenter ServerService.deleteServer / ChannelService.deleteChannel
  };

  if (!token) return null;

  return (
    <main 
      className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white"
      onClick={() => setContextMenu(null)}
    >
       {/* HEADER */}
       {/* ... (Header Code identique) ... */}

       <div className="flex-1 flex overflow-hidden">
          
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={servers} // Données dynamiques
              channels={channels} // Données dynamiques
              currentUser={currentUser}
              currentServerId={currentServerId || 0}
              currentChannelId={currentChannelId || 0}
              onSelectServer={setCurrentServerId}
              onSelectChannel={setCurrentChannelId}
              onCreateChannel={() => { setInputValue(""); setIsCreateChannelOpen(true); }}
              onCreateServer={() => { setInputValue(""); setIsCreateServerOpen(true); }}
              onContextMenu={handleContextMenu}
            />
          </aside>
          
          <section className="flex-1 min-w-0 flex flex-col">
             {/* Vérification qu'on a bien un channel sélectionné */}
             {currentChannel ? (
                <ChatWindow 
                  channel={currentChannel}
                  messages={messages}
                  onSendMessage={sendMessage}
                />
             ) : (
                <div className="flex-1 flex items-center justify-center text-gray-500 font-mono">
                   NO_SIGNAL_DETECTED <br/> SELECT_OR_CREATE_CHANNEL
                </div>
             )}
          </section>

          <aside className="w-64 shrink-0 hidden lg:block">
            <UserList users={currentUser ? [currentUser] : []} />
          </aside>
       </div>

       {/* MODALES */}
       <Modal
         isOpen={isCreateChannelOpen}
         onClose={() => setIsCreateChannelOpen(false)}
         title="NEW_FREQUENCY"
         onConfirm={handleCreateChannel}
         confirmLabel="CREATE"
       >
         <div className="space-y-4">
           <p className="font-mono text-sm text-gray-400">Enter channel designation:</p>
           <Input autoFocus placeholder="e.g. general-chat" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
         </div>
       </Modal>

       <Modal
         isOpen={isCreateServerOpen}
         onClose={() => setIsCreateServerOpen(false)}
         title="DEPLOY_SERVER"
         onConfirm={handleCreateServer}
         confirmLabel="DEPLOY"
       >
         <div className="space-y-4">
           <p className="font-mono text-sm text-gray-400">Server Identity Name:</p>
           <Input autoFocus placeholder="e.g. The Underground" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
         </div>
       </Modal>

       {/* ... (Autres modales inchangées) ... */}
       <ContextMenu position={contextMenu} onClose={() => setContextMenu(null)} onAction={handleContextMenuAction} />

    </main>
  );
}