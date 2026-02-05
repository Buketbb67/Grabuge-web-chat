"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Services & Hooks
import { ServerService } from "../../services/server.service";
import { ChannelService } from "../../services/channel.service";
import { UserService } from "../../services/user.service";
import { useChatSocket } from "../../hooks/useChatSocket";
import { useServerRole } from "../../hooks/useServerRole"; 
import { User, Channel, Server, Invite } from "../../types/chat";

// UI Components
import SidebarNavigation from "../../components/chat/SidebarNavigation";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";
import ContextMenu, { ContextMenuPosition } from "../../components/ui/ContextMenu";
import ChatHeader from "../../components/chat/ChatHeader";
import ChatModals from "../../components/chat/ChatModals";
import InviteCodeModal from "../../components/chat/InviteCodeModal";

export default function ChatPage() {
  const router = useRouter();
  
  // -- DATA STATES --
  const [token, setToken] = useState<string | null>(null);
  const [servers, setServers] = useState<Server[]>([]);
  const [channels, setChannels] = useState<Channel[]>([]);
  const [usersList, setUsersList] = useState<User[]>([]); 

  const [currentServerId, setCurrentServerId] = useState<number | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState<number | null>(null);
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);

  // -- UI STATES --
  const [modals, setModals] = useState({
    createChannel: false,
    createServer: false,
    joinServer: false,
    rename: false
  });
  
  const [renameTarget, setRenameTarget] = useState<{id: number, type: 'channel'|'server'} | null>(null);
  const [inputValue, setInputValue] = useState("");
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  const [showInviteCodeModal, setShowInviteCodeModal] = useState(false);
  const [inviteData, setInviteData] = useState<Invite | null>(null);

  // --- HOOK DE RÔLE ---
  const { role, isOwner, isAdmin } = useServerRole(currentServerId, currentUser, usersList);

  const closeAllModals = () => {
    setModals({ createChannel: false, createServer: false, joinServer: false, rename: false });
    setInputValue("");
    setShowInviteCodeModal(false);
    setInviteData(null);
  };

  // 1. INITIALISATION
  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) { router.push("/"); return; }
    setToken(storedToken);

    const initData = async () => {
      try {
        const userProfile = await UserService.getMe();
        const base64Url = storedToken.split('.')[1];
        const payload = JSON.parse(window.atob(base64Url.replace(/-/g, '+').replace(/_/g, '/')));
        setCurrentUser({ ...userProfile, id: Number(payload.sub) });

        const userServers = await ServerService.getUserServers(Number(payload.sub));
        setServers(userServers);
        if (userServers.length > 0 && !currentServerId) setCurrentServerId(userServers[0].id);
      } catch (e) {
        router.push("/");
      }
    };
    initData();
  }, [router]);

  // 2. LOAD SERVER CONTENT
  useEffect(() => {
    if (!currentServerId) return;
    const loadServerData = async () => {
      try {
        const [serverChannels, members] = await Promise.all([
          ChannelService.getServerChannels(currentServerId),
          ServerService.getServerMembers(currentServerId)
        ]);
        
        setChannels(serverChannels);
        setUsersList(members);
        
        if (serverChannels.length > 0) setCurrentChannelId(serverChannels[0].id);
        else setCurrentChannelId(null);
      } catch {
        setChannels([]);
        setUsersList([]);
      }
    };
    loadServerData();
  }, [currentServerId]);

  const { messages, isConnected, sendMessage, isTyping, sendTyping, deleteMessage } = useChatSocket(token, currentChannelId || 0);
  const currentChannel = channels.find(c => c.id === currentChannelId);

  // -- HANDLERS --

  const handleCreateChannel = async () => {
    if (!inputValue.trim() || !currentServerId || !isAdmin) return;
    const newChannel = await ChannelService.createChannel(currentServerId, inputValue);
    setChannels(prev => [...prev, newChannel]);
    setCurrentChannelId(newChannel.id);
    closeAllModals();
  };

  const handleCreateServer = async () => {
    if (!inputValue.trim() || !currentUser) return;
    const newServer = await ServerService.createServer(inputValue);
    setServers(prev => [...prev, newServer]);
    setCurrentServerId(newServer.id);
    closeAllModals();
  };

  const handleJoinServer = async () => {
    if (!inputValue.trim()) return;
    try {
        await ServerService.joinServerByInvite(inputValue.trim());
        if (currentUser) {
            const userServers = await ServerService.getUserServers(currentUser.id);
            setServers(userServers);
        }
        closeAllModals();
    } catch (e) { alert("Failed to join. Invalid code?"); }
  };

  const handleRenameConfirm = async () => {
    if (!renameTarget || !inputValue.trim()) return;
    if (!isAdmin) { closeAllModals(); return; }

    if (renameTarget.type === 'server') {
        setServers(prev => prev.map(s => s.id === renameTarget.id ? { ...s, name: inputValue } : s));
        await ServerService.renameServer(renameTarget.id, inputValue);
    } else {
        setChannels(prev => prev.map(c => c.id === renameTarget.id ? { ...c, name: inputValue } : c));
        await ChannelService.renameChannel(renameTarget.id, inputValue);
    }
    closeAllModals();
  };

  // -- CONTEXT MENU (MODIFIÉ) --

  const handleContextMenu = async (e: React.MouseEvent, type: 'channel' | 'server' | 'user', id: number) => {
    e.preventDefault();
    let targetRole = role; 

    // Détermination du rôle sur l'élément cliqué
    if (type === 'server' && id !== currentServerId && currentUser) {
        targetRole = await ServerService.getUserRole(id, currentUser.id);
    }

    const isTargetAdmin = targetRole.toLowerCase() === 'owner' || targetRole.toLowerCase() === 'admin';

    // --- SÉCURITÉ : NE PAS AFFICHER SI LE MENU EST VIDE ---
    // Si c'est un channel et qu'on n'est pas admin, on n'affiche rien du tout
    if (type === 'channel' && !isTargetAdmin) return;
    
    // Si c'est un utilisateur et qu'on n'est pas admin (pour modérer), on n'affiche rien
    if (type === 'user' && !isTargetAdmin) return;

    setContextMenu({ x: e.pageX, y: e.pageY, type, id, userRole: targetRole });
  };

  const handleContextMenuAction = async (action: string, id: number, type: 'channel' | 'server' | 'user') => {
    setContextMenu(null);

    if (type === 'channel') {
        if (!isAdmin) return;
        if (action === 'delete') {
            if(!confirm("DELETE CHANNEL?")) return;
            setChannels(prev => prev.filter(c => c.id !== id));
            await ChannelService.deleteChannel(id);
        } else if (action === 'rename') {
            setRenameTarget({ id, type: 'channel' });
            setModals(p => ({...p, rename: true}));
        }
        return;
    }

    if (type === 'server') {
        if (action === 'invite') {
            try {
                const invite = await ServerService.createInvite(id);
                setInviteData(invite);
                setShowInviteCodeModal(true);
            } catch { alert("Invite generation failed."); }
        } else if (action === 'leave') {
            if (isOwner && id === currentServerId) return alert("OWNER_LOCK");
            if(!confirm("LEAVE SERVER?")) return;
            await ServerService.leaveServer(id);
            setServers(prev => prev.filter(s => s.id !== id));
            if(currentServerId === id) setCurrentServerId(null);
        } else if (action === 'delete') {
            if (!isOwner) return;
            if(!confirm("DESTROY SERVER?")) return;
            await ServerService.deleteServer(id);
            setServers(prev => prev.filter(s => s.id !== id));
            if(currentServerId === id) setCurrentServerId(null);
        } else if (action === 'rename') {
            if (!isAdmin) return;
            setRenameTarget({ id, type: 'server' });
            setModals(p => ({...p, rename: true}));
        }
        return;
    }

    if (type === 'user' && isAdmin) {
        try {
            if (action === 'ban') {
                if(confirm("BAN_USER?")) await ServerService.updateMemberRole(currentServerId!, id, "Banned");
            } else if (action === 'promote') {
                await ServerService.updateMemberRole(currentServerId!, id, "Admin");
            }
            const updatedMembers = await ServerService.getServerMembers(currentServerId!);
            setUsersList(updatedMembers);
        } catch(e) { console.error(e); }
    }
  };

  if (!token) return null;

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white" onClick={() => setContextMenu(null)}>
       <ChatHeader isConnected={isConnected} currentUser={currentUser} onLogout={() => { localStorage.removeItem("grabuge_token"); router.push("/"); }} />

       <div className="flex-1 flex overflow-hidden">
          <aside className="w-64 shrink-0 hidden md:block border-r border-white/5">
            <SidebarNavigation 
              servers={servers} channels={channels} currentUser={currentUser}
              currentServerId={currentServerId || 0} currentChannelId={currentChannelId || 0}
              myRole={role} 
              onSelectServer={setCurrentServerId} onSelectChannel={setCurrentChannelId}
              onCreateChannel={() => setModals(p => ({...p, createChannel: true}))}
              onCreateServer={() => setModals(p => ({...p, createServer: true}))}
              onJoinServer={() => setModals(p => ({...p, joinServer: true}))}
              onContextMenu={handleContextMenu}
            />
          </aside>
          
          <section className="flex-1 min-w-0 flex flex-col">
            {currentChannel ? (
                <ChatWindow 
                  channel={currentChannel} messages={messages}
                  onSendMessage={sendMessage} onSendTyping={sendTyping} isTyping={isTyping}
                  currentUser={currentUser} onDeleteMessage={deleteMessage}
                />
             ) : (
                <div className="flex-1 flex items-center justify-center text-gray-600 font-mono text-xs uppercase tracking-tighter">
                  [ No_Signal ]
                </div>
             )}
          </section>

          <aside className="w-64 shrink-0 hidden lg:block border-l border-white/5">
            <UserList users={usersList} onContextMenu={handleContextMenu} />
          </aside>
       </div>

       <ChatModals 
          isCreateChannelOpen={modals.createChannel} isCreateServerOpen={modals.createServer}
          isJoinServerOpen={modals.joinServer} isRenameOpen={modals.rename}
          closeAll={closeAllModals}
          onCreateChannel={handleCreateChannel} onCreateServer={handleCreateServer}
          onJoinServer={handleJoinServer} onRename={handleRenameConfirm}
          inputValue={inputValue} setInputValue={setInputValue}
       />

       {contextMenu && <ContextMenu position={contextMenu} onClose={() => setContextMenu(null)} onAction={handleContextMenuAction} />}
       {showInviteCodeModal && inviteData && <InviteCodeModal invite={inviteData} onClose={closeAllModals} />}
    </main>
  );
}