"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

import { ServerService } from "../../services/server.service";
import { ChannelService } from "../../services/channel.service";
import { UserService } from "../../services/user.service";

import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat";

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

  const [isCreateChannelOpen, setIsCreateChannelOpen] = useState(false);
  const [isCreateServerOpen, setIsCreateServerOpen] = useState(false);
  const [isJoinServerOpen, setIsJoinServerOpen] = useState(false);
  const [isRenameOpen, setIsRenameOpen] = useState(false);
  
  const [renameTarget, setRenameTarget] = useState<{id: number, type: 'channel'|'server'} | null>(null);
  const [inputValue, setInputValue] = useState("");
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) { router.push("/"); return; }
    setToken(storedToken);

    const initData = async () => {
      try {
        const base64Url = storedToken.split('.')[1];
        const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
        const payload = JSON.parse(decodeURIComponent(window.atob(base64).split('').map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)).join('')));
        const userId = parseInt(payload.sub);

        try {
            const userProfile = await UserService.getMe();
            setCurrentUser({ ...userProfile, id: userId });
        } catch {
            setCurrentUser({ id: userId, username: `User_${userId}`, isOnline: true });
        }

        const userServers = await ServerService.getUserServers(userId);
        setServers(userServers);
        if (userServers.length > 0) setCurrentServerId(userServers[0].id);
      } catch (e) {
        console.error(e);
        router.push("/");
      }
    };
    initData();
  }, [router]);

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
      } catch {
        setChannels([]);
        setUsersList([]);
      }
    };
    loadServerData();
  }, [currentServerId]);

  const { messages, isConnected, sendMessage, isTyping, sendTyping, deleteMessage } = useChatSocket(token, currentChannelId || 0);
  const currentChannel = channels.find(c => c.id === currentChannelId);

  // --- LOGIQUE RÔLES ---
  // On récupère le rôle dans le serveur actif depuis la liste des serveurs
  const currentServer = servers.find(s => s.id === currentServerId);
  const myRole = (currentServer?.role || 'member').toLowerCase(); // 'owner', 'admin', 'member'

  // -- HANDLERS CRUD --
  const handleJoinServer = async () => {
    if (!inputValue.trim()) return;
    const serverIdToJoin = parseInt(inputValue);
    if (isNaN(serverIdToJoin)) { alert("ID must be a number"); return; }
    try {
        await ServerService.joinServer(serverIdToJoin);
        if (currentUser) {
            const userServers = await ServerService.getUserServers(currentUser.id);
            setServers(userServers);
            setCurrentServerId(serverIdToJoin);
        }
        setIsJoinServerOpen(false);
        setInputValue("");
    } catch (e) { alert("Failed to join."); }
  };

  const handleCreateServer = async () => {
    if (!inputValue.trim() || !currentUser) return;
    const newServer = await ServerService.createServer(inputValue);
    setServers([...servers, newServer]);
    setCurrentServerId(newServer.id);
    setIsCreateServerOpen(false);
    setInputValue("");
  };

  const handleCreateChannel = async () => {
    if (!inputValue.trim() || !currentServerId) return;
    const newChannel = await ChannelService.createChannel(currentServerId, inputValue);
    setChannels([...channels, newChannel]);
    setCurrentChannelId(newChannel.id);
    setIsCreateChannelOpen(false);
    setInputValue("");
  };

  const handleContextMenu = (e: React.MouseEvent, type: 'channel' | 'server' | 'user', id: number) => {
    e.preventDefault();
    setContextMenu({ x: e.pageX, y: e.pageY, type, id });
  };

  const handleContextMenuAction = async (action: string, id: number, type: 'channel' | 'server' | 'user') => {
    setContextMenu(null);

    if (type === 'user') {
        if (myRole === 'member') return;

        const targetUser = usersList.find(u => u.id === id);
        if (!targetUser) return;
        
        if (targetUser.role?.toLowerCase() === 'owner') {
             alert("ACCESS_DENIED: Cannot target Owner.");
             return;
        }

        // Sécurité : Un Admin ne peut pas toucher un autre Admin
        if (myRole === 'admin' && targetUser.role?.toLowerCase() === 'admin') {
             alert("ACCESS_DENIED: Cannot target fellow Admin.");
             return;
        }

        try {
            if (action === 'ban') {
                if(confirm(`BAN USER ${targetUser.username}?`)) await ServerService.updateMemberRole(currentServerId!, id, "Banned");
            } else if (action === 'promote') {
                await ServerService.updateMemberRole(currentServerId!, id, "Admin");
            } else if (action === 'demote') {
                await ServerService.updateMemberRole(currentServerId!, id, "Member");
            }
            const members = await ServerService.getServerMembers(currentServerId!);
            setUsersList(members);
        } catch(e) { console.error(e); }
        return;
    }

    // 2. ACTIONS SERVEUR
    if (type === 'server') {
        if (action === 'leave') {
            if(!confirm("LEAVE THIS SERVER?")) return;
            setServers(prev => prev.filter(s => s.id !== id));
            if(currentServerId === id) setCurrentServerId(null);
            await ServerService.leaveServer(id);
        } else if (action === 'delete') {
            // Sécurité : Seul Owner peut supprimer
            if (myRole !== 'owner') { alert("ACCESS_DENIED: Owner Only."); return; }
            if(!confirm("DESTROY SERVER?")) return;
            setServers(prev => prev.filter(s => s.id !== id));
            await ServerService.deleteServer(id);
            if(currentServerId === id) setCurrentServerId(null);
        } else if (action === 'rename') {
             // Admin ou Owner
            if (myRole === 'member') { alert("ACCESS_DENIED"); return; }
            setRenameTarget({ id, type: 'server' });
            setInputValue(""); 
            setIsRenameOpen(true);
        }
        return;
    }

    // 3. ACTIONS CHANNEL
    if (type === 'channel') {
        if (myRole === 'member') { alert("ACCESS_DENIED"); return; }
        
        if (action === 'delete') {
             setChannels(prev => prev.filter(c => c.id !== id));
             await ChannelService.deleteChannel(id);
        } else if (action === 'rename') {
             setRenameTarget({ id, type: 'channel' });
             setInputValue("");
             setIsRenameOpen(true);
        }
    }
  };

  const handleRenameConfirm = async () => {
    if (!renameTarget || !inputValue.trim()) return;
    if (renameTarget.type === 'server') {
        setServers(prev => prev.map(s => s.id === renameTarget.id ? { ...s, name: inputValue } : s));
        await ServerService.renameServer(renameTarget.id, inputValue);
    } else {
        setChannels(prev => prev.map(c => c.id === renameTarget.id ? { ...c, name: inputValue } : c));
        await ChannelService.renameChannel(renameTarget.id, inputValue);
    }
    setIsRenameOpen(false);
    setInputValue("");
    setRenameTarget(null);
  };

  if (!token) return null;

  // Calcul pour l'affichage conditionnel du menu contextuel
  // On passe 'filteredContextMenu' pour ne montrer que les options valides
  const renderContextMenu = () => {
      if (!contextMenu) return null;
      
      // Si c'est un clic sur 'server' mais que ce n'est PAS le serveur actif (cas rare), on assume member
      // Mais généralement on clique sur le serveur actif dans la liste
      // Simplification : on laisse ContextMenu générique, mais on filtre visuellement
      
      return (
        <ContextMenu 
           position={contextMenu} 
           onClose={() => setContextMenu(null)} 
           onAction={handleContextMenuAction} 
        />
      );
      // Note: Idéalement, on devrait modifier ContextMenu.tsx pour prendre une prop `allowedActions`
      // ou passer `myRole` au ContextMenu pour qu'il filtre lui-même l'affichage.
      // Pour l'instant, le backend bloquera et handleContextMenuAction fait les checks.
  };

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white" onClick={() => setContextMenu(null)}>
       <header className="h-12 border-b-3 border-grabuge-white bg-grabuge-black flex items-center justify-between px-4 shrink-0 z-20 relative">
          <div className="flex items-center gap-4">
            <div className={`w-3 h-3 border border-black ${isConnected ? "bg-grabuge-acid shadow-[0_0_10px_#E6FF00]" : "bg-grabuge-danger animate-pulse"}`}></div>
            <h1 className="font-display font-black italic text-xl tracking-tighter ml-1">
              GRABUGE<span className="text-grabuge-acid">_CLIENT</span> <span className="text-xs font-mono font-normal opacity-50 not-italic">v1.0</span>
            </h1>
          </div>
          <div className="flex items-center gap-6">
            <div className="hidden md:flex flex-col items-end leading-none">
              <span className="font-mono text-[10px] text-gray-500">LOGGED_AS</span>
              <span className="font-mono text-sm font-bold text-grabuge-white uppercase">{currentUser?.username || "LOADING..."}</span>
            </div>
            <button onClick={() => { localStorage.removeItem("grabuge_token"); router.push("/"); }} className="font-mono text-[10px] text-grabuge-danger hover:bg-grabuge-danger hover:text-white px-2 py-1 border border-grabuge-danger/30 hover:border-grabuge-danger transition-all uppercase">[LOGOUT]</button>
          </div>
       </header>

       <div className="flex-1 flex overflow-hidden">
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={servers}
              channels={channels} 
              currentUser={currentUser}
              currentServerId={currentServerId || 0}
              currentChannelId={currentChannelId || 0}
              myRole={myRole}
              onSelectServer={setCurrentServerId}
              onSelectChannel={setCurrentChannelId}
              onCreateChannel={() => { setInputValue(""); setIsCreateChannelOpen(true); }}
              onCreateServer={() => { setInputValue(""); setIsCreateServerOpen(true); }}
              onJoinServer={() => { setInputValue(""); setIsJoinServerOpen(true); }}
              onContextMenu={handleContextMenu}
            />
          </aside>
          
          <section className="flex-1 min-w-0 flex flex-col">
            {currentChannel ? (
                <ChatWindow 
                  channel={currentChannel}
                  messages={messages}
                  onSendMessage={sendMessage}
                  onSendTyping={sendTyping}
                  isTyping={isTyping}
                  currentUser={currentUser}
                  onDeleteMessage={deleteMessage}
                />
             ) : (
                <div className="flex-1 flex items-center justify-center text-gray-500 font-mono">NO_SIGNAL</div>
             )}
          </section>

          <aside className="w-64 shrink-0 hidden lg:block border-l-3 border-grabuge-white bg-grabuge-black">
            <UserList users={usersList} onContextMenu={handleContextMenu} />
          </aside>
       </div>

       {/* MODALES */}
       <Modal isOpen={isCreateChannelOpen} onClose={() => setIsCreateChannelOpen(false)} title="NEW_FREQUENCY" onConfirm={handleCreateChannel} confirmLabel="CREATE">
         <Input autoFocus placeholder="e.g. general-chat" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       <Modal isOpen={isCreateServerOpen} onClose={() => setIsCreateServerOpen(false)} title="DEPLOY_SERVER" onConfirm={handleCreateServer} confirmLabel="DEPLOY">
         <Input autoFocus placeholder="e.g. The Underground" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       <Modal isOpen={isJoinServerOpen} onClose={() => setIsJoinServerOpen(false)} title="JOIN_SERVER" onConfirm={handleJoinServer} confirmLabel="CONNECT">
         <div className="space-y-4">
             <p className="font-mono text-xs text-gray-400">Target Server ID:</p>
             <Input autoFocus placeholder="e.g. 104" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
         </div>
       </Modal>
       <Modal isOpen={isRenameOpen} onClose={() => setIsRenameOpen(false)} title="RENAME_ENTITY" onConfirm={handleRenameConfirm} confirmLabel="UPDATE">
         <Input autoFocus placeholder="New name..." value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       
       {renderContextMenu()}
    </main>
  );
}