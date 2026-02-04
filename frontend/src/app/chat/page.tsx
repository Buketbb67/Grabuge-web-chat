"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Services
import { ServerService } from "../../services/server.service";
import { ChannelService } from "../../services/channel.service";
import { UserService } from "../../services/user.service";

import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat";

// Composants
import SidebarNavigation from "../../components/chat/SidebarNavigation";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";
import Modal from "../../components/ui/Modal";
import ContextMenu, { ContextMenuPosition } from "../../components/ui/ContextMenu";
import Input from "../../components/ui/Input";

export default function ChatPage() {
  const router = useRouter();
  
  // -- STATES --
  const [token, setToken] = useState<string | null>(null);
  const [servers, setServers] = useState<Server[]>([]);
  const [channels, setChannels] = useState<Channel[]>([]);
  const [usersList, setUsersList] = useState<User[]>([]); 

  const [currentServerId, setCurrentServerId] = useState<number | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState<number | null>(null);
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);

  // States UI
  const [isCreateChannelOpen, setIsCreateChannelOpen] = useState(false);
  const [isCreateServerOpen, setIsCreateServerOpen] = useState(false);
  const [isRenameOpen, setIsRenameOpen] = useState(false);
  const [inputValue, setInputValue] = useState("");
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  // 1. INITIALISATION & AUTH
  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) { router.push("/"); return; }
    setToken(storedToken);

    const initData = async () => {
      try {
        const base64Url = storedToken.split('.')[1];
        const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
        const jsonPayload = decodeURIComponent(window.atob(base64).split('').map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)).join(''));
        const payload = JSON.parse(jsonPayload);
        const userId = parseInt(payload.sub);

        try {
            const userProfile = await UserService.getMe();
            setCurrentUser({ ...userProfile, id: userId });
        } catch (e) {
            console.error("Failed to fetch profile", e);
            setCurrentUser({ id: userId, username: `User_${userId}`, isOnline: true });
        }

        const userServers = await ServerService.getUserServers(userId);
        setServers(userServers);
        
        if (userServers.length > 0) {
          setCurrentServerId(userServers[0].id);
        }
      } catch (e) {
        console.error(e);
        router.push("/");
      }
    };

    initData();
  }, [router]);

  // 2. CHARGEMENT CHANNELS & MEMBRES
  useEffect(() => {
    if (!currentServerId) return;

    const loadServerData = async () => {
      try {
        const serverChannels = await ChannelService.getServerChannels(currentServerId);
        setChannels(serverChannels);
        if (serverChannels.length > 0) setCurrentChannelId(serverChannels[0].id);
        else setCurrentChannelId(null);

        const members = await ServerService.getServerMembers(currentServerId);
        setUsersList(members);

      } catch (error) {
        console.error("Failed to load server data", error);
        setChannels([]);
        setUsersList([]);
      }
    };

    loadServerData();
  }, [currentServerId]);

  const { messages, isConnected, sendMessage } = useChatSocket(token, currentChannelId || 0);
  const currentChannel = channels.find(c => c.id === currentChannelId);

  // -- HANDLERS --
  const handleCreateServer = async () => {
    if (!inputValue.trim() || !currentUser) return;
    try {
      const newServer = await ServerService.createServer(inputValue);
      setServers([...servers, newServer]);
      setCurrentServerId(newServer.id);
      setIsCreateServerOpen(false);
      setInputValue("");
    } catch (e) { alert("Error creating server"); }
  };

  const handleCreateChannel = async () => {
    if (!inputValue.trim() || !currentServerId) return;
    try {
      const newChannel = await ChannelService.createChannel(currentServerId, inputValue);
      setChannels([...channels, newChannel]);
      setCurrentChannelId(newChannel.id);
      setIsCreateChannelOpen(false);
      setInputValue("");
    } catch (e) { alert("Error creating channel"); }
  };

  const handleContextMenu = (e: React.MouseEvent, type: 'channel' | 'server', id: number) => {
    e.preventDefault();
    setContextMenu({ x: e.pageX, y: e.pageY, type, id });
  };
  const handleContextMenuAction = (action: 'rename' | 'delete', id: number, type: 'channel' | 'server') => {
    setContextMenu(null);
    console.log("Action TODO:", action, type, id);
  };

  if (!token) return null;

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white" onClick={() => setContextMenu(null)}>
       {/* HEADER */}
       <header className="h-12 border-b-3 border-grabuge-white bg-grabuge-black flex items-center justify-between px-4 shrink-0 z-20 relative">
          
          {/* GAUCHE : Logo & Statut */}
          <div className="flex items-center gap-4">
            <div className={`w-3 h-3 border border-black ${isConnected ? "bg-grabuge-acid shadow-[0_0_10px_#E6FF00]" : "bg-grabuge-danger animate-pulse"}`}></div>
            <h1 className="font-display font-black italic text-xl tracking-tighter ml-1">
              GRABUGE<span className="text-grabuge-acid">_CLIENT</span> <span className="text-xs font-mono font-normal opacity-50 not-italic">v1.0</span>
            </h1>
          </div>
          
          {/* DROITE : User info & Logout */}
          <div className="flex items-center gap-6">
            <div className="hidden md:flex flex-col items-end leading-none">
              <span className="font-mono text-[10px] text-gray-500">LOGGED_AS</span>
              <span className="font-mono text-sm font-bold text-grabuge-white uppercase">{currentUser?.username || "LOADING..."}</span>
            </div>
            
            {/* BOUTON LOGGOUT*/}
            <button 
               onClick={() => { localStorage.removeItem("grabuge_token"); router.push("/"); }}
               className="font-mono text-[10px] text-grabuge-danger hover:bg-grabuge-danger hover:text-white px-2 py-1 border border-grabuge-danger/30 hover:border-grabuge-danger transition-all uppercase"
            >
              [LOGOUT]
            </button>
          </div>
       </header>

       {/* LAYOUT */}
       <div className="flex-1 flex overflow-hidden">
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={servers}
              channels={channels} 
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
            {currentChannel ? (
                <ChatWindow 
                  channel={currentChannel}
                  messages={messages}
                  onSendMessage={sendMessage}
                />
             ) : (
                <div className="flex-1 flex items-center justify-center text-gray-500 font-mono">
                   NO_SIGNAL
                </div>
             )}
          </section>

          <aside className="w-64 shrink-0 hidden lg:block border-l-3 border-grabuge-white bg-grabuge-black">
            <UserList users={usersList} />
          </aside>
       </div>

       {/* MODALES & CONTEXT MENU */}
       <Modal isOpen={isCreateChannelOpen} onClose={() => setIsCreateChannelOpen(false)} title="NEW_FREQUENCY" onConfirm={handleCreateChannel} confirmLabel="CREATE">
         <Input autoFocus placeholder="e.g. general-chat" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       <Modal isOpen={isCreateServerOpen} onClose={() => setIsCreateServerOpen(false)} title="DEPLOY_SERVER" onConfirm={handleCreateServer} confirmLabel="DEPLOY">
         <Input autoFocus placeholder="e.g. The Underground" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       <Modal isOpen={isRenameOpen} onClose={() => setIsRenameOpen(false)} title="RENAME_ENTITY" onConfirm={() => setIsRenameOpen(false)} confirmLabel="UPDATE">
         <Input autoFocus placeholder="New name..." value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       <ContextMenu position={contextMenu} onClose={() => setContextMenu(null)} onAction={handleContextMenuAction} />
    </main>
  );
}